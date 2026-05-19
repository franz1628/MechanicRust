use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;
use std::time::Duration;

pub async fn init_db(database_url: &str) -> MySqlPool {
    MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect(database_url)
        .await
        .unwrap_or_else(|err| {
            panic!(
                "Failed to connect to MySQL database at '{}': {}. Verify that MySQL is running, the credentials are correct, and the database is reachable.",
                database_url,
                err
            )
        })
}
