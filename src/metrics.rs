use super::{App, Decision, Error, Request, Shared, Tier, error};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    sync::mpsc::{SyncSender, sync_channel},
    time::Duration,
};
use tokio::{sync::oneshot, time::Instant};

enum Job {
    Write(String, Value),
    Read(String, oneshot::Sender<rusqlite::Result<Vec<Value>>>),
}
pub struct Store(SyncSender<Job>);
impl Store {
    pub fn open(path: &str) -> (Self, oneshot::Receiver<()>) {
        let mut db = Connection::open(path).expect("open metrics");
        db.execute_batch("PRAGMA journal_mode=WAL;
 CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY, tenant TEXT NOT NULL, payload TEXT NOT NULL);
 CREATE INDEX IF NOT EXISTS recent ON events(tenant,id);").expect("initialize metrics");
        let (tx, rx) = sync_channel(1024);
        let (done, drained) = oneshot::channel();
        std::thread::spawn(move || {
            for job in rx {
                match job {
                    Job::Write(tenant, v) => {
                        if save(&mut db, &tenant, v).is_err() {
                            eprintln!("metadata write failed")
                        }
                    }
                    Job::Read(tenant, reply) => {
                        let _ = reply.send(read(&db, &tenant));
                    }
                }
            }
            drop(db);
            let _ = done.send(());
        });
        (Self(tx), drained)
    }
}
fn save(db: &mut Connection, tenant: &str, v: Value) -> rusqlite::Result<()> {
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO events(tenant,payload) VALUES(?,?)",
        params![tenant, v.to_string()],
    )?;
    tx.execute("DELETE FROM events WHERE tenant=?1 AND id <= (SELECT id FROM events WHERE tenant=?1 ORDER BY id DESC LIMIT 1 OFFSET 500)",[tenant])?;
    tx.commit()
}
fn read(db: &Connection, tenant: &str) -> rusqlite::Result<Vec<Value>> {
    let mut query =
        db.prepare("SELECT payload FROM events WHERE tenant=? ORDER BY id DESC LIMIT 100")?;
    query
        .query_map([tenant], |row| {
            serde_json::from_str(&row.get::<_, String>(0)?)
                .map_err(|_| rusqlite::Error::InvalidQuery)
        })?
        .collect()
}
pub async fn recent(
    State(app): State<Shared>,
    h: HeaderMap,
) -> Result<(HeaderMap, Json<Vec<Value>>), Error> {
    let tenant = app.tenant(&h)?;
    let (tx, rx) = oneshot::channel();
    let busy = || error(StatusCode::SERVICE_UNAVAILABLE, "Metrics unavailable");
    app.store
        .0
        .try_send(Job::Read(tenant.to_string(), tx))
        .map_err(|_| busy())?;
    let rows = tokio::time::timeout(Duration::from_secs(2), rx)
        .await
        .map_err(|_| busy())?
        .map_err(|_| busy())?
        .map_err(|_| busy())?;
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "private, no-store".parse().unwrap());
    Ok((headers, Json(rows)))
}
pub struct Trace {
    app: Shared,
    tenant: String,
    start: Instant,
    provider: Duration,
    active_wait: Option<Instant>,
    pub status: &'static str,
    pub attempts: usize,
    pub tier: Tier,
    pub output: usize,
    input: usize,
    decision: Decision,
    cache: &'static str,
    pub id: String,
    stream: bool,
}
impl Trace {
    pub fn new(
        app: &Shared,
        tenant: &str,
        start: Instant,
        r: &Request,
        d: Decision,
        cache: &'static str,
    ) -> Self {
        Self {
            app: app.clone(),
            tenant: tenant.into(),
            start,
            provider: Duration::ZERO,
            active_wait: None,
            status: "cancelled",
            attempts: 0,
            tier: d.tier,
            output: 0,
            input: r
                .messages
                .iter()
                .map(|m| m.content.split_whitespace().count())
                .sum(),
            decision: d,
            cache,
            id: format!("chatcmpl-{}", uuid::Uuid::new_v4()),
            stream: r.stream,
        }
    }
    pub async fn part(
        &mut self,
        m: &super::Model,
        i: usize,
        attempt: u8,
        end: Instant,
    ) -> Result<&'static str, ()> {
        let started = Instant::now();
        self.active_wait = Some(started);
        let result = super::token(m, i, attempt, end).await;
        self.active_wait = None;
        self.provider += started.elapsed();
        if result.is_ok() {
            self.output += 1;
        }
        result
    }
}
fn cost(tokens: usize, price: u32) -> f64 {
    tokens as f64 * price as f64 / 1_000_000.
}
impl Drop for Trace {
    fn drop(&mut self) {
        let App { cfg: c, store, .. } = &*self.app;
        let d = &self.decision;
        // Cancellation drops the provider future before part() resumes.
        if let Some(started) = self.active_wait {
            self.provider += started.elapsed();
        }
        let elapsed = self.start.elapsed();
        let tokens = self.input + self.output;
        let price = cost(tokens, c.model(self.tier).usd_per_million);
        let hit = self.cache == "hit";
        let v = json!({
        "id":self.id,"time":std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis(),
        "model":c.model(self.tier).id,"initial":c.model(d.tier).id,"premium":self.tier==Tier::Premium,
        "reason":d.reason,"score":d.score,"threshold":c.threshold,"policy":c.version(),"safe":c.model(c.safe).id,"uncertainty":c.uncertainty,
        "status":self.status,"cache":self.cache,"attempts":self.attempts,"stream":self.stream,
        "input":self.input,"output":self.output,"cost":if hit{0.}else{price},"saved":if hit{price}else{0.},"baseline":cost(tokens,c.premium.usd_per_million),
        "ms":elapsed.as_secs_f64()*1000.,"provider":self.provider.as_secs_f64()*1000.,"overhead":elapsed.saturating_sub(self.provider).as_secs_f64()*1000.
        });
        if store
            .0
            .try_send(Job::Write(self.tenant.clone(), v))
            .is_err()
        {
            eprintln!("metadata queue unavailable");
        }
    }
}
#[test]
fn million_token_price() {
    assert_eq!(cost(500, 10), 0.005);
}
