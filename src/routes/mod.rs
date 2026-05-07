pub mod health;

use axum::Router;
use crate::config::Config;

pub fn router() -> Router<Config> {
    Router::new()
        .merge(health::router())
}