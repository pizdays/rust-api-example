use diesel::r2d2::{self, ConnectionManager};
use diesel::{MysqlConnection, PgConnection, SqliteConnection};
use mongodb::{Client, Database};
use std::sync::Arc;

// Type aliases for connection pools
pub type PgPool = r2d2::Pool<ConnectionManager<PgConnection>>;
pub type MysqlPool = r2d2::Pool<ConnectionManager<MysqlConnection>>;
pub type SqlitePool = r2d2::Pool<ConnectionManager<SqliteConnection>>;

#[derive(Clone)]
pub struct DatabaseConfig {
    pub pg_pool: Option<Arc<PgPool>>,
    pub mysql_pool: Option<Arc<MysqlPool>>,
    pub sqlite_pool: Option<Arc<SqlitePool>>,
    pub mongodb: Option<Arc<Database>>,
}

impl DatabaseConfig {
    pub async fn new(config: &crate::config::AppConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let mut db_config = DatabaseConfig {
            pg_pool: None,
            mysql_pool: None,
            sqlite_pool: None,
            mongodb: None,
        };

        // Initialize PostgreSQL pool
        if let Some(postgres_url) = &config.postgres_url {
            let manager = ConnectionManager::<PgConnection>::new(postgres_url);
            let pool = r2d2::Pool::builder()
                .build(manager)
                .expect("Failed to create PostgreSQL pool");
            db_config.pg_pool = Some(Arc::new(pool));
            log::info!("PostgreSQL pool initialized");
        }

        // Initialize MySQL pool
        if let Some(mysql_url) = &config.mysql_url {
            let manager = ConnectionManager::<MysqlConnection>::new(mysql_url);
            let pool = r2d2::Pool::builder()
                .build(manager)
                .expect("Failed to create MySQL pool");
            db_config.mysql_pool = Some(Arc::new(pool));
            log::info!("MySQL pool initialized");
        }

        // Initialize SQLite pool
        if let Some(sqlite_url) = &config.sqlite_url {
            let manager = ConnectionManager::<SqliteConnection>::new(sqlite_url);
            let pool = r2d2::Pool::builder()
                .build(manager)
                .expect("Failed to create SQLite pool");
            db_config.sqlite_pool = Some(Arc::new(pool));
            log::info!("SQLite pool initialized");
        }

        // Initialize MongoDB
        if let Some(mongodb_uri) = &config.mongodb_uri {
            if let Some(db_name) = &config.mongodb_database {
                let client = Client::with_uri_str(mongodb_uri).await?;
                let database = client.database(db_name);
                db_config.mongodb = Some(Arc::new(database));
                log::info!("MongoDB initialized");
            }
        }

        Ok(db_config)
    }
}
