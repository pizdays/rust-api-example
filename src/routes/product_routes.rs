use crate::dto::{ApiResponse, CreateProductRequest, UpdateProductRequest, ProductResponse, ProductListResponse};
use crate::services::ProductService;
use rocket::serde::json::Json;
use rocket::{State, delete, get, post, put};
use std::sync::Arc;
use validator::Validate;

#[post("/products", format = "json", data = "<request>")]
pub async fn create_product(
    request: Json<CreateProductRequest>,
    product_service: &State<Arc<ProductService>>,
) -> ApiResponse<ProductResponse> {
    // Validate request
    if let Err(errors) = request.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .flat_map(|(_, errors)| errors.iter().map(|e| e.message.as_ref().unwrap().to_string()))
            .collect();
        return ApiResponse::error_with_details(
            "Validation failed".to_string(),
            error_messages,
        );
    }

    match product_service.create_product(request.into_inner()).await {
        Ok(product) => ApiResponse::success_with_message(product, "Product created successfully".to_string()),
        Err(e) => ApiResponse::error(e),
    }
}

#[get("/products/<product_id>")]
pub async fn get_product(
    product_id: String,
    product_service: &State<Arc<ProductService>>,
) -> ApiResponse<ProductResponse> {
    match product_service.get_product(&product_id).await {
        Ok(product) => ApiResponse::success(product),
        Err(e) => ApiResponse::error(e),
    }
}

#[get("/products?<page>&<per_page>")]
pub async fn list_products(
    page: Option<i64>,
    per_page: Option<i64>,
    product_service: &State<Arc<ProductService>>,
) -> ApiResponse<ProductListResponse> {
    let page = page.unwrap_or(1);
    let per_page = per_page.unwrap_or(10);

    match product_service.list_products(page, per_page).await {
        Ok(response) => ApiResponse::success(response),
        Err(e) => ApiResponse::error(e),
    }
}

#[put("/products/<product_id>", format = "json", data = "<request>")]
pub async fn update_product(
    product_id: String,
    request: Json<UpdateProductRequest>,
    product_service: &State<Arc<ProductService>>,
) -> ApiResponse<ProductResponse> {
    // Validate request
    if let Err(errors) = request.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .flat_map(|(_, errors)| errors.iter().map(|e| e.message.as_ref().unwrap().to_string()))
            .collect();
        return ApiResponse::error_with_details(
            "Validation failed".to_string(),
            error_messages,
        );
    }

    match product_service.update_product(&product_id, request.into_inner()).await {
        Ok(product) => ApiResponse::success_with_message(product, "Product updated successfully".to_string()),
        Err(e) => ApiResponse::error(e),
    }
}

#[delete("/products/<product_id>")]
pub async fn delete_product(
    product_id: String,
    product_service: &State<Arc<ProductService>>,
) -> ApiResponse<String> {
    match product_service.delete_product(&product_id).await {
        Ok(message) => ApiResponse::success(message),
        Err(e) => ApiResponse::error(e),
    }
}
