pub mod database;

use std::env;

#[derive(Clone)]
pub struct AppConfig {
    pub postgres_url: Option<String>,
    pub mysql_url: Option<String>,
    pub sqlite_url: Option<String>,
    pub mongodb_uri: Option<String>,
    pub mongodb_database: Option<String>,
    pub default_database: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();

        Self {
            postgres_url: env::var("POSTGRES_URL").ok(),
            mysql_url: env::var("MYSQL_URL").ok(),
            sqlite_url: env::var("SQLITE_URL").ok(),
            mongodb_uri: env::var("MONGODB_URI").ok(),
            mongodb_database: env::var("MONGODB_DATABASE").ok(),
            default_database: env::var("DEFAULT_DATABASE")
                .unwrap_or_else(|_| "postgres".to_string()),
        }
    }
}
