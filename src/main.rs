mod config;
mod routes;

use config::Config;
use tracing::info;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = Config::from_env();

    tracing_subscriber::fmt()
        .with_env_filter(&config.log_level)
        .init();

    let addr = config.addr();
    let app = routes::router().with_state(config);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    info!("update-server listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}