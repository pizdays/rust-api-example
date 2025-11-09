use serde::{Deserialize, Serialize};
use validator::Validate;

// Request DTO for creating a new product
#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 200, message = "Product name must be between 1 and 200 characters"))]
    pub name: String,

    #[validate(length(max = 1000))]
    pub description: Option<String>,

    #[validate(range(min = 0.0, message = "Price must be greater than or equal to 0"))]
    pub price: f64,

    #[validate(range(min = 0, message = "Stock quantity must be greater than or equal to 0"))]
    pub stock_quantity: i32,
}

// Request DTO for updating product
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: Option<String>,

    #[validate(length(max = 1000))]
    pub description: Option<String>,

    #[validate(range(min = 0.0))]
    pub price: Option<f64>,

    #[validate(range(min = 0))]
    pub stock_quantity: Option<i32>,
}

// Response DTO for product data
#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub price: f64,
    pub stock_quantity: i32,
    pub created_at: String,
    pub updated_at: String,
}

// Response DTO for product list with pagination
#[derive(Debug, Serialize)]
pub struct ProductListResponse {
    pub products: Vec<ProductResponse>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}
