mod config;
mod routes;

use config::Config;
use tracing::info;
use tracing_subscriber::prelude::*;
use tower_http::trace::TraceLayer;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = Config::from_env();

    // tracing_subscriber::fmt()
    //     .with_env_filter(&config.log_level)
    //     .init();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info,tower_http=debug"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let addr = config.addr();
    let app = routes::router().with_state(config).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    info!("update-server listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}