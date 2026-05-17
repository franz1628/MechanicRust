use axum::{
    routing::get,
    Json,
    Router,
};
use serde::Serialize;

#[derive(Serialize)]
struct Usuario {
    id: u32,
    nombre: String,
}

async fn home() -> &'static str {
    "API Rust funcionando 🚀"
}

async fn obtener_usuario() -> Json<Usuario> {
    Json(Usuario {
        id: 1,
        nombre: "Carlos".to_string(),
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/usuario", get(obtener_usuario));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Servidor en http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}