use axum::{extract::{Path, State}, http::StatusCode, Json};
use crate::models::{Brand, BrandUpdate, NewBrand};
use crate::services::BrandService;
use sqlx::MySqlPool;

pub async fn get_all_brands(State(pool): State<MySqlPool>) -> Result<Json<Vec<Brand>>, StatusCode> {
    let service = BrandService::new(pool.clone());
    service
        .list_brands()
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn get_brand_by_id(
    State(pool): State<MySqlPool>,
    Path(id): Path<u32>,
) -> Result<Json<Brand>, StatusCode> {
    let service = BrandService::new(pool.clone());
    match service.get_brand(id).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        Some(brand) => Ok(Json(brand)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn create_brand(
    State(pool): State<MySqlPool>,
    Json(payload): Json<NewBrand>,
) -> Result<(StatusCode, Json<Brand>), StatusCode> {
    let service = BrandService::new(pool.clone());
    service
        .create_brand(payload)
        .await
        .map(|brand| (StatusCode::CREATED, Json(brand)))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn update_brand(
    State(pool): State<MySqlPool>,
    Path(id): Path<u32>,
    Json(payload): Json<BrandUpdate>,
) -> Result<Json<Brand>, StatusCode> {
    let service = BrandService::new(pool.clone());
    match service.update_brand(id, payload).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        Some(brand) => Ok(Json(brand)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn delete_brand(
    State(pool): State<MySqlPool>,
    Path(id): Path<u32>,
) -> StatusCode {
    let service = BrandService::new(pool.clone());
    match service.delete_brand(id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
