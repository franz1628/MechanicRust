use axum::{routing::get, Router};
use crate::controllers::brand_controller;
use sqlx::MySqlPool;

pub fn brand_router() -> Router<MySqlPool> {
    Router::new()
        .route("/brands", get(brand_controller::get_all_brands).post(brand_controller::create_brand))
        .route(
            "/brands/:id",
            get(brand_controller::get_brand_by_id)
                .put(brand_controller::update_brand)
                .delete(brand_controller::delete_brand),
        )
}
