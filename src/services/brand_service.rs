use crate::models::{Brand, BrandUpdate, NewBrand};
use crate::repository::BrandRepository;
use sqlx::MySqlPool;

pub struct BrandService {
    repository: BrandRepository,
}

impl BrandService {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            repository: BrandRepository::new(pool),
        }
    }

    pub async fn list_brands(&self) -> Result<Vec<Brand>, sqlx::Error> {
        self.repository.list().await
    }

    pub async fn get_brand(&self, id: u32) -> Result<Option<Brand>, sqlx::Error> {
        self.repository.find_by_id(id).await
    }

    pub async fn create_brand(&self, payload: NewBrand) -> Result<Brand, sqlx::Error> {
        self.repository.create(payload).await
    }

    pub async fn update_brand(&self, id: u32, payload: BrandUpdate) -> Result<Option<Brand>, sqlx::Error> {
        self.repository.update(id, payload).await
    }

    pub async fn delete_brand(&self, id: u32) -> Result<bool, sqlx::Error> {
        self.repository.delete(id).await
    }
}
