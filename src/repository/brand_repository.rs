use crate::models::{Brand, BrandUpdate, NewBrand};
use sqlx::MySqlPool;

pub struct BrandRepository {
    pool: MySqlPool,
}

impl BrandRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<Brand>, sqlx::Error> {
        sqlx::query_as::<_, Brand>(
            "SELECT id, name, description, logo, photo, state, DATE_FORMAT(created_at, '%Y-%m-%dT%H:%i:%s') AS created_at, DATE_FORMAT(updated_at, '%Y-%m-%dT%H:%i:%s') AS updated_at FROM brands",
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find_by_id(&self, id: u32) -> Result<Option<Brand>, sqlx::Error> {
        sqlx::query_as::<_, Brand>(
            "SELECT id, name, description, logo, photo, state, DATE_FORMAT(created_at, '%Y-%m-%dT%H:%i:%s') AS created_at, DATE_FORMAT(updated_at, '%Y-%m-%dT%H:%i:%s') AS updated_at FROM brands WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn create(&self, new_brand: NewBrand) -> Result<Brand, sqlx::Error> {
        let result = sqlx::query(
            "INSERT INTO brands (name, description, logo, photo, state) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&new_brand.name)
        .bind(&new_brand.description)
        .bind(&new_brand.logo)
        .bind(&new_brand.photo)
        .bind(new_brand.state)
        .execute(&self.pool)
        .await?;

        let id = result.last_insert_id() as u32;
        self.find_by_id(id).await?.ok_or(sqlx::Error::RowNotFound)
    }

    pub async fn update(&self, id: u32, update: BrandUpdate) -> Result<Option<Brand>, sqlx::Error> {
        let mut brand = match self.find_by_id(id).await? {
            Some(existing) => existing,
            None => return Ok(None),
        };

        if let Some(name) = update.name {
            brand.name = name;
        }
        if let Some(description) = update.description {
            brand.description = description;
        }
        if let Some(logo) = update.logo {
            brand.logo = logo;
        }
        if let Some(photo) = update.photo {
            brand.photo = photo;
        }
        if let Some(state) = update.state {
            brand.state = state;
        }

        let rows_affected = sqlx::query(
            "UPDATE brands SET name = ?, description = ?, logo = ?, photo = ?, state = ? WHERE id = ?",
        )
        .bind(&brand.name)
        .bind(&brand.description)
        .bind(&brand.logo)
        .bind(&brand.photo)
        .bind(brand.state)
        .bind(id)
        .execute(&self.pool)
        .await?
        .rows_affected();

        if rows_affected == 0 {
            Ok(None)
        } else {
            self.find_by_id(id).await
        }
    }

    pub async fn delete(&self, id: u32) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM brands WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
