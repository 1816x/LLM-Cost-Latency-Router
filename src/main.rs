use std::env;
#[tokio::main]
async fn main() {
    let config =
        std::fs::read(env::var("CONFIG").unwrap_or("config.json".into())).expect("read config");
    let keys = env::var("ROUTER_KEYS").expect("set ROUTER_KEYS to JSON mapping keys to tenants");
    let api = router::with_db(
        serde_json::from_slice(&config).expect("parse config"),
        serde_json::from_str(&keys).unwrap_or_else(|_| panic!("invalid key map")),
        &env::var("ROUTER_DB").unwrap_or("router.db".into()),
    );
    let listener =
        tokio::net::TcpListener::bind(env::var("BIND").unwrap_or("127.0.0.1:3000".into()))
            .await
            .unwrap();
    axum::serve(listener, api)
        .with_graceful_shutdown(shutdown())
        .await
        .unwrap()
}

async fn shutdown() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
        tokio::select! {_=tokio::signal::ctrl_c()=>{},_=terminate.recv()=>{}}
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await.unwrap();
}
