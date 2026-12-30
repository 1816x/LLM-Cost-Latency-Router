use std::env;
#[tokio::main]
async fn main() {
    let config =
        std::fs::read(env::var("CONFIG").unwrap_or("config.json".into())).expect("read config");
    let keys = env::var("ROUTER_KEYS").expect("set ROUTER_KEYS to JSON mapping keys to tenants");
    let api = router::app(
        serde_json::from_slice(&config).expect("parse config"),
        serde_json::from_str(&keys).unwrap_or_else(|_| panic!("invalid key map")),
    );
    let listener =
        tokio::net::TcpListener::bind(env::var("BIND").unwrap_or("127.0.0.1:3000".into()))
            .await
            .unwrap();
    axum::serve(listener, api).await.unwrap()
}
