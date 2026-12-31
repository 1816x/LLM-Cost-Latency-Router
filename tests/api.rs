use reqwest::{Client, Response};
use router::{Config, Fault, Tier};
use serde_json::{Value, json};
use std::time::Duration;
fn config() -> Config {
    let mut c: Config = serde_json::from_str(include_str!("../config.json")).unwrap();
    c.cheap.latency_ms = 2;
    c.premium.latency_ms = 2;
    c.safe = Tier::Cheap;
    c.classifier = false;
    c.threshold = 0.5;
    c
}
async fn server(c: Config) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let app = router::app(
        c,
        [("one".into(), "a".into()), ("two".into(), "b".into())].into(),
    );
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    url
}
fn body(stream: bool) -> Value {
    json!({"model":"auto","messages":[{"role":"user","content":"hello"}],"stream":stream})
}
async fn post(url: &str, key: &str, b: Value) -> Response {
    Client::new()
        .post(format!("{url}/v1/chat/completions"))
        .bearer_auth(key)
        .json(&b)
        .send()
        .await
        .unwrap()
}
#[tokio::test]
async fn contract() {
    let u = server(config()).await;
    assert_eq!(post(&u, "bad", body(false)).await.status(), 401);
    let mut b = body(false);
    b["tenant"] = json!("b");
    assert!(
        post(&u, "one", b)
            .await
            .text()
            .await
            .unwrap()
            .contains("unknown field")
    );
    let r = post(&u, "one", body(false))
        .await
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(r["usage"]["total_tokens"], 5);
    assert_eq!(
        Client::new()
            .get(format!("{u}/health"))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(
        Client::new()
            .get(format!("{u}/v1/models"))
            .bearer_auth("one")
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap()["data"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
#[tokio::test]
async fn timeout_before_first_token() {
    let mut c = config();
    c.cheap.timeout_ms = 8;
    c.cheap.fault = Fault::Timeout;
    let u = server(c).await;
    let r = post(&u, "one", body(true)).await;
    assert_eq!(r.headers()["x-attempts"], "3");
    assert_eq!(r.headers()["x-fallback"], "true");
    let text = r.text().await.unwrap();
    assert!(
        text.contains("mock-pro") && !text.contains("mock-mini") && text.ends_with("[DONE]\n\n")
    );
    let mut b = body(false);
    b["model"] = json!("mock-mini");
    assert_eq!(post(&u, "one", b).await.status(), 502);
}
#[tokio::test]
async fn mid_stream() {
    let mut c = config();
    c.cheap.fault = Fault::MidStream;
    let text = post(&server(c).await, "one", body(true))
        .await
        .text()
        .await
        .unwrap();
    assert!(
        text.contains("mock-mini")
            && text.contains("stream_error")
            && !text.contains("mock-pro")
            && !text.contains("DONE")
    );
}
#[tokio::test]
async fn disconnect_cancels() {
    let mut c = config();
    c.concurrency = 1;
    c.cheap.latency_ms = 300;
    let u = server(c).await;
    let mut r = post(&u, "one", body(true)).await;
    assert!(r.chunk().await.unwrap().is_some());
    let mut b = body(false);
    b["model"] = json!("premium");
    assert_eq!(post(&u, "two", b.clone()).await.status(), 429);
    tokio::time::sleep(Duration::from_millis(100)).await;
    drop(r);
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(post(&u, "two", b).await.status(), 200);
    let history = recent(&u, "one").await.json::<Value>().await.unwrap();
    assert_eq!(history[0]["status"], "cancelled");
    assert!(history[0]["provider"].as_f64().unwrap() >= 390.);
    assert_eq!(history[0]["output"], 1);
}
#[test]
fn rejects_invalid_config() {
    let mut c = config();
    c.retries = 12;
    assert!(c.validate().is_err());
}
#[tokio::test]
async fn length_rule() {
    let u = server(config()).await;
    let mut b = body(false);
    b["messages"][0]["content"] = json!("x".repeat(120));
    let r = post(&u, "one", b).await;
    assert_eq!(r.headers()["x-route-model"], "mock-pro");
    assert_eq!(r.headers()["x-route-score"], "0.5");
}
#[tokio::test]
async fn deployed_classifier() {
    let cfg: Config = serde_json::from_str(include_str!("../config.json")).unwrap();
    let u = server(cfg).await;
    let cases: Vec<(String, f64)> =
        serde_json::from_str(include_str!("../models/parity.json")).unwrap();
    for (prompt, p) in cases {
        let mut b = body(false);
        b["messages"][0]["content"] = json!(prompt);
        let r = post(&u, "one", b).await;
        assert_eq!(r.headers()["x-route-version"], "logistic-v1");
        assert!(
            (r.headers()["x-route-score"]
                .to_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
                - p)
                .abs()
                < 1e-6
        );
    }
}
#[tokio::test]
async fn scoped_cache() {
    let u = server(config()).await;
    let b = body(false);
    assert_eq!(
        post(&u, "one", b.clone()).await.headers()["x-cache"],
        "miss"
    );
    let r = post(&u, "one", b.clone()).await;
    assert_eq!(r.headers()["x-cache"], "hit");
    assert_eq!(r.headers()["x-attempts"], "0");
    assert_eq!(
        post(&u, "two", b.clone()).await.headers()["x-cache"],
        "miss"
    );
    for (name, value, want) in [
        ("temperature", json!(-0.0), "hit"),
        ("temperature", json!(0.5), "bypass"),
        ("bypass_cache", json!(true), "bypass"),
        ("stream", json!(true), "miss"),
        ("model", json!("premium"), "miss"),
    ] {
        let mut req = b.clone();
        req[name] = value;
        assert_eq!(post(&u, "one", req).await.headers()["x-cache"], want);
    }
    for (field, v) in [("content", "hello "), ("role", "system")] {
        let mut req = b.clone();
        req["messages"][0][field] = json!(v);
        assert_eq!(post(&u, "one", req).await.headers()["x-cache"], "miss");
    }
}
#[tokio::test]
async fn expiry_and_eviction() {
    let mut cfg = config();
    cfg.cache_ttl_ms = 100;
    cfg.cache_entries = 1;
    let u = server(cfg).await;
    for (key, state) in [
        ("one", "miss"),
        ("one", "hit"),
        ("two", "miss"),
        ("one", "miss"),
    ] {
        assert_eq!(post(&u, key, body(false)).await.headers()["x-cache"], state);
    }
    tokio::time::sleep(Duration::from_millis(110)).await;
    assert_eq!(
        post(&u, "one", body(false)).await.headers()["x-cache"],
        "miss"
    );
}
async fn recent(u: &str, key: &str) -> Response {
    Client::new()
        .get(format!("{u}/api/recent"))
        .bearer_auth(key)
        .send()
        .await
        .unwrap()
}
#[tokio::test]
async fn tenant_metrics_and_cost() {
    let u = server(config()).await;
    for _ in 0..2 {
        assert_eq!(post(&u, "one", body(false)).await.status(), 200);
    }
    assert_eq!(recent(&u, "bad").await.status(), 401);
    assert_eq!(
        recent(&u, "two").await.json::<Value>().await.unwrap(),
        json!([])
    );
    let events = recent(&u, "one").await.json::<Value>().await.unwrap();
    assert!(!events.to_string().contains("hello"));
    assert_eq!(events[0]["cost"], 0.);
    assert_eq!(events[0]["saved"], 0.000005);
    assert_eq!(events[1]["baseline"], 0.00005);
    assert_eq!(events[1]["cost"], 0.000005);
}

#[tokio::test]
async fn drain_persists_the_last_event() {
    let db = std::env::temp_dir().join(format!("{}.db", uuid::Uuid::new_v4()));
    let (app, done) = router::with_db(
        config(),
        [("one".into(), "a".into())].into(),
        db.to_str().unwrap(),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let u = format!("http://{}", listener.local_addr().unwrap());
    let (stop, signal) = tokio::sync::oneshot::channel();
    let service = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async { signal.await.unwrap() })
            .await
            .unwrap()
    });
    let r = post(&u, "one", body(true)).await;
    stop.send(()).unwrap();
    assert!(r.text().await.unwrap().contains("[DONE]"));
    service.await.unwrap();
    tokio::time::timeout(Duration::from_secs(3), done)
        .await
        .unwrap()
        .unwrap();
    let count: i64 = rusqlite::Connection::open(&db)
        .unwrap()
        .query_row("select count(*) from events", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    std::fs::remove_file(db).unwrap();
}
