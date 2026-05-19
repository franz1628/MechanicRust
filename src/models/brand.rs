use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Brand {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub logo: String,
    pub photo: String,
    pub state: u32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NewBrand {
    pub name: String,
    pub description: String,
    pub logo: String,
    pub photo: String,
    pub state: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BrandUpdate {
    pub name: Option<String>,
    pub description: Option<String>,
    pub logo: Option<String>,
    pub photo: Option<String>,
    pub state: Option<u32>,
}

impl Brand {
    pub fn sample() -> Self {
        Self {
            id: 1,
            name: "Marca Ejemplo".to_string(),
            description: "Descripción de ejemplo".to_string(),
            logo: "".to_string(),
            photo: "".to_string(),
            state: 1,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    pub fn from_new(id: u32, new_brand: NewBrand) -> Self {
        Self {
            id,
            name: new_brand.name,
            description: new_brand.description,
            logo: new_brand.logo,
            photo: new_brand.photo,
            state: new_brand.state,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    pub fn apply_update(mut self, update: BrandUpdate) -> Self {
        if let Some(name) = update.name {
            self.name = name;
        }
        if let Some(description) = update.description {
            self.description = description;
        }
        if let Some(logo) = update.logo {
            self.logo = logo;
        }
        if let Some(photo) = update.photo {
            self.photo = photo;
        }
        if let Some(state) = update.state {
            self.state = state;
        }
        self.updated_at = "2026-01-02T00:00:00Z".to_string();
        self
    }
}
