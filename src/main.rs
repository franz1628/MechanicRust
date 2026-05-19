use axum::{routing::get, Router};
use dotenvy::dotenv;
use hola_rust::config::init_db;
use hola_rust::routes::brand_routes::brand_router;
use sqlx::MySqlPool;
use std::env;

async fn home() -> &'static str {
    "API Rust funcionando 🚀"
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db_pool: MySqlPool = init_db(&database_url).await;

    let app = Router::new()
        .route("/", get(home))
        .nest("/api", brand_router())
        .with_state(db_pool.clone());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Servidor en http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}