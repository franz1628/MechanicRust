use axum::{body::Body, http::Request, Router};
use hyper::body::to_bytes;
use hyper::StatusCode;
use hola_rust::routes::brand_routes::brand_router;
use serde_json::json;

#[tokio::test]
async fn get_brands_returns_ok() {
    let app = Router::new().nest("/api", brand_router());
    let request = Request::builder()
        .uri("/api/brands")
        .method("GET")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body()).await.unwrap();
    let brands: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(brands.is_array());
}

#[tokio::test]
async fn create_brand_returns_created() {
    let app = Router::new().nest("/api", brand_router());
    let payload = json!({
        "name": "Nueva Marca",
        "description": "Marca de prueba",
        "logo": "logo.png",
        "photo": "photo.png",
        "state": 1
    });

    let request = Request::builder()
        .uri("/api/brands")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
}
