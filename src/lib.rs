mod cache;
mod config;
mod metrics;
mod policy;
use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, FromRequest, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
pub use config::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, convert::Infallible, sync::Arc, time::Duration};
use tokio::{
    sync::Semaphore,
    time::{Instant, sleep, timeout_at},
};

struct App {
    store: metrics::Store,
    cache: Arc<cache::Cache>,
    classifier: Option<policy::Classifier>,
    cfg: Config,
    keys: HashMap<String, String>,
    slots: Arc<Semaphore>,
}
type Shared = Arc<App>;
type Error = (StatusCode, Json<Value>);
fn error(code: StatusCode, msg: &str) -> Error {
    (
        code,
        Json(json!({"error":{"message":msg,"type":code.canonical_reason()}})),
    )
}
fn bad(msg: &str) -> Error {
    error(StatusCode::BAD_REQUEST, msg)
}
impl App {
    fn tenant(&self, h: &HeaderMap) -> Result<&str, Error> {
        h.get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .and_then(|k| self.keys.get(k))
            .map(String::as_str)
            .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "Invalid bearer key"))
    }
}
pub fn app(cfg: Config, keys: HashMap<String, String>) -> Router {
    with_db(cfg, keys, ":memory:").0
}
fn select_policy(cfg: &mut Config, accepted: bool) {
    if cfg.classifier && !accepted {
        cfg.classifier = false;
        cfg.threshold = 0.5;
    }
}

#[test]
fn rejected_candidate_uses_validation_rules() {
    let mut c: Config = serde_json::from_str(include_str!("../config.json")).unwrap();
    select_policy(&mut c, false);
    assert_eq!(c.version(), "rules-v1");
    assert_eq!(c.threshold, 0.5);
}

pub fn with_db(
    mut cfg: Config,
    keys: HashMap<String, String>,
    path: &str,
) -> (Router, tokio::sync::oneshot::Receiver<()>) {
    cfg.validate().expect("configuration");
    assert!(
        !keys.is_empty()
            && keys
                .iter()
                .all(|(k, v)| !k.trim().is_empty() && !v.trim().is_empty()),
        "missing key or tenant"
    );
    let slots = Arc::new(Semaphore::new(cfg.concurrency));
    let validation: Value =
        serde_json::from_str(include_str!("../models/validation.json")).unwrap();
    select_policy(&mut cfg, validation["accepted"] == true);
    let classifier = if cfg.classifier {
        policy::Classifier::load(include_bytes!("../models/candidate.onnx"))
    } else {
        None
    };
    let (store, drained) = metrics::Store::open(path);
    let router = Router::new()
        .fallback_service(tower_http::services::ServeDir::new("web/dist"))
        .route("/api/recent", get(metrics::recent))
        .route("/health", get(|| async { "ok" }))
        .route("/v1/models", get(models))
        .route("/v1/chat/completions", post(chat))
        .layer(DefaultBodyLimit::max(65536))
        .with_state(Arc::new(App {
            store,
            cache: Arc::new(cache::Cache::new(cfg.cache_entries, cfg.cache_ttl_ms)),
            classifier,
            cfg,
            keys,
            slots,
        }));
    (router, drained)
}
async fn models(State(a): State<Shared>, h: HeaderMap) -> Result<Json<Value>, Error> {
    a.tenant(&h)?;
    Ok(Json(
        json!({"object":"list","data":([&a.cfg.cheap.id,&a.cfg.premium.id]).map(|id|json!({"object":"model","id":id,"owned_by":"mock","created":0}))}),
    ))
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Message {
    role: String,
    content: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    model: String,
    messages: Vec<Message>,
    #[serde(default)]
    stream: bool,
    #[serde(default)]
    temperature: f64,
    #[serde(default)]
    bypass_cache: bool,
}

#[derive(Clone, Copy)]
struct Decision {
    tier: Tier,
    reason: &'static str,
    score: f64,
    forced: bool,
}
fn route(a: &App, r: &Request) -> Result<Decision, Error> {
    let c = &a.cfg;
    let tier = match r.model.as_str() {
        "auto" => {
            if c.classifier {
                return Ok(policy::decide(
                    c,
                    a.classifier
                        .as_ref()
                        .and_then(|m| m.predict(&r.messages.last().unwrap().content)),
                ));
            }
            let score = (r.messages.last().unwrap().content.len() as f64 / 240.).min(1.);
            return Ok(Decision {
                tier: if score >= c.threshold {
                    Tier::Premium
                } else {
                    Tier::Cheap
                },
                score,
                reason: "length",
                forced: false,
            });
        }
        "cheap" => Tier::Cheap,
        "premium" => Tier::Premium,
        id if id == c.cheap.id => Tier::Cheap,
        id if id == c.premium.id => Tier::Premium,
        _ => return Err(bad("Unknown model or tier")),
    };
    Ok(Decision {
        tier,
        reason: "forced",
        score: 0.,
        forced: true,
    })
}

const TOKENS: [&str; 4] = ["Mock ", "response ", "from ", "gateway."];
async fn next(
    trace: &mut metrics::Trace,
    cached: Option<[&'static str; TOKENS.len()]>,
    m: &Model,
    i: usize,
    attempt: u8,
    end: Instant,
) -> Result<&'static str, ()> {
    if let Some(parts) = cached {
        trace.output += 1;
        Ok(parts[i])
    } else {
        trace.part(m, i, attempt, end).await
    }
}
async fn token(m: &Model, i: usize, attempt: u8, end: Instant) -> Result<&'static str, ()> {
    timeout_at(
        end.min(Instant::now() + Duration::from_millis(m.timeout_ms)),
        async {
            if m.fault == Fault::Timeout {
                std::future::pending::<()>().await
            }
            sleep(Duration::from_millis(m.latency_ms)).await;
            if m.fault == Fault::Fail
                || (attempt == 0 && m.fault == Fault::FailOnce)
                || (i == 1 && m.fault == Fault::MidStream)
            {
                Err(())
            } else {
                Ok(TOKENS[i])
            }
        },
    )
    .await
    .unwrap_or(Err(()))
}
fn event(value: Value) -> Result<String, Infallible> {
    Ok(format!("data: {value}\n\n"))
}
async fn chat(State(a): State<Shared>, req: axum::extract::Request) -> Result<Response, Error> {
    let start = Instant::now();
    let tenant = a.tenant(req.headers())?;
    let permit = a
        .slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| error(StatusCode::TOO_MANY_REQUESTS, "Busy"))?;
    let body = tokio::time::timeout(
        Duration::from_secs(5),
        Json::<Request>::from_request(req, &a),
    )
    .await
    .map_err(|_| error(StatusCode::REQUEST_TIMEOUT, "Body timeout"))?;
    let Json(r) = body.map_err(|e| error(e.status(), &e.body_text()))?;
    if !(0.0..=2.).contains(&r.temperature)
        || r.messages.is_empty()
        || r.messages.iter().any(|m| {
            !matches!(m.role.as_str(), "user" | "assistant" | "system")
                || m.content.trim().is_empty()
        })
    {
        return Err(bad(
            "Expected nonempty text messages with user, assistant or system roles and temperature in [0,2]",
        ));
    }
    let c = &a.cfg;
    let d = route(&a, &r)?;
    let end = Instant::now() + Duration::from_millis(c.deadline_ms);
    let mut attempts = 0;
    let mut last = d.tier;
    let cache = a.cache.clone();
    let key = cache.key(tenant, &r, &c.model(d.tier).id);
    let cached = key.and_then(|k| cache.get(k));
    let cache_state = match (key, cached) {
        (_, Some(_)) => "hit",
        (None, _) => "bypass",
        _ => "miss",
    };
    let mut trace = metrics::Trace::new(&a, tenant, start, &r, d, cache_state);
    let result = 'choose: {
        if let Some(parts) = cached {
            trace.output = 1;
            break 'choose Some((d.tier, c.model(d.tier).clone(), 0, parts[0]));
        }
        for tier in [d.tier, d.tier.other()] {
            if tier != d.tier && d.forced {
                break;
            }
            let m = c.model(tier);
            for attempt in 0..=c.retries {
                if Instant::now() >= end {
                    break;
                }
                attempts += 1;
                last = tier;
                trace.tier = tier;
                trace.attempts = attempts;
                if let Ok(first) = trace.part(m, 0, attempt, end).await {
                    break 'choose Some((tier, m.clone(), attempt, first));
                }
            }
        }
        None
    };
    let decorate = |mut response: Response, tier: Tier| {
        for (name, value) in [
            ("x-cache", cache_state.into()),
            ("x-route-initial", c.model(d.tier).id.clone()),
            ("x-route-model", c.model(tier).id.clone()),
            ("x-route-reason", d.reason.into()),
            ("x-route-score", d.score.to_string()),
            ("x-route-threshold", c.threshold.to_string()),
            ("x-route-version", c.version().into()),
            ("x-fallback", (tier != d.tier).to_string()),
            ("x-attempts", attempts.to_string()),
        ] {
            response.headers_mut().insert(name, value.parse().unwrap());
        }
        response
    };
    let Some((tier, m, attempt, first)) = result else {
        trace.status = "error";
        return Ok(decorate(
            error(StatusCode::BAD_GATEWAY, "Upstream failed before output").into_response(),
            last,
        ));
    };
    let write_key = if tier == d.tier && cached.is_none() {
        key
    } else {
        None
    };
    let id = trace.id.clone();
    let created = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    let response = if r.stream {
        let stream = async_stream::stream! {
            let _hold = permit;
            let chunk = |delta: Value, finish: Option<&str>| json!({
                "id": id, "created": created, "object": "chat.completion.chunk", "model": m.id,
                "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]
            });
            yield event(chunk(json!({"role":"assistant","content":first}), None));
            for i in 1..TOKENS.len() {
                match next(&mut trace, cached, &m, i, attempt, end).await {
                    Ok(s) => yield event(chunk(json!({"content":s}), None)),
                    Err(()) => {
                        trace.status = "error";
                        drop(trace);
                        yield event(json!({"error":{"message":"Upstream interrupted","type":"stream_error"}}));
                        return
                    }
                }
            }
            trace.status = "ok";
            cache.insert(write_key, TOKENS);
            drop(trace);
            yield event(chunk(json!({}), Some("stop")));
            yield Ok("data: [DONE]\n\n".to_owned());
        };
        Response::builder()
            .header("content-type", "text/event-stream")
            .header("cache-control", "no-store")
            .body(Body::from_stream(stream))
            .unwrap()
    } else {
        let mut content = first.to_owned();
        for i in 1..TOKENS.len() {
            match next(&mut trace, cached, &m, i, attempt, end).await {
                Ok(part) => content.push_str(part),
                Err(()) => {
                    trace.status = "error";
                    return Ok(decorate(
                        error(StatusCode::BAD_GATEWAY, "Upstream interrupted").into_response(),
                        tier,
                    ));
                }
            }
        }
        trace.status = "ok";
        cache.insert(write_key, TOKENS);
        let input: usize = r
            .messages
            .iter()
            .map(|m| m.content.split_whitespace().count())
            .sum();
        Json(json!({"id":id,"created":created,"object":"chat.completion","model":m.id,"choices":[{"index":0,"message":{"role":"assistant","content":content},"finish_reason":"stop"}],"usage":{"prompt_tokens":input,"completion_tokens":TOKENS.len(),"total_tokens":input+TOKENS.len()}})).into_response()
    };
    Ok(decorate(response, tier))
}
