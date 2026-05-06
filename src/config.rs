use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub releases_dir: String,
    pub log_level: String
}

impl Config {
    pub fn from_env() -> Self {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
        let port = env::var("PORT").unwrap_or_else(|_| "8080".into()).parse().unwrap_or(8080);
        let releases_dir = env::var("RELEASES_DIR").unwrap_or_else(|_| "./releases".into());
        let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into());

        Config {
            host,
            port,
            releases_dir,
            log_level
        }
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}