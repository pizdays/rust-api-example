use crate::dto::{
    ApiResponse, CreateUserRequest, UpdateUserRequest, UserResponse,
    CreateProductRequest, UpdateProductRequest, ProductResponse, ProductListResponse,
};
use crate::services::{UserService, ProductService};
use rocket::serde::json::Json;
use rocket::{State, delete, get, post, put};
use serde::Serialize;
use std::sync::Arc;
use validator::Validate;

// ========== Health Check ==========

#[derive(Serialize)]
pub struct HealthResponse {
    status: String,
    version: String,
}

#[get("/health")]
pub fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

// ========== User Routes ==========

#[post("/users", format = "json", data = "<request>")]
pub async fn create_user(
    request: Json<CreateUserRequest>,
    user_service: &State<Arc<UserService>>,
) -> ApiResponse<UserResponse> {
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

    match user_service.create_user(request.into_inner()).await {
        Ok(user) => ApiResponse::success_with_message(user, "User created successfully".to_string()),
        Err(e) => ApiResponse::error(e),
    }
}

#[get("/users/<user_id>")]
pub async fn get_user(
    user_id: String,
    user_service: &State<Arc<UserService>>,
) -> ApiResponse<UserResponse> {
    match user_service.get_user(&user_id).await {
        Ok(user) => ApiResponse::success(user),
        Err(e) => ApiResponse::error(e),
    }
}

#[get("/users")]
pub async fn list_users(
    user_service: &State<Arc<UserService>>,
) -> ApiResponse<Vec<UserResponse>> {
    match user_service.list_users().await {
        Ok(users) => ApiResponse::success(users),
        Err(e) => ApiResponse::error(e),
    }
}

#[put("/users/<user_id>", format = "json", data = "<request>")]
pub async fn update_user(
    user_id: String,
    request: Json<UpdateUserRequest>,
    user_service: &State<Arc<UserService>>,
) -> ApiResponse<UserResponse> {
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

    match user_service.update_user(&user_id, request.into_inner()).await {
        Ok(user) => ApiResponse::success_with_message(user, "User updated successfully".to_string()),
        Err(e) => ApiResponse::error(e),
    }
}

#[delete("/users/<user_id>")]
pub async fn delete_user(
    user_id: String,
    user_service: &State<Arc<UserService>>,
) -> ApiResponse<String> {
    match user_service.delete_user(&user_id).await {
        Ok(message) => ApiResponse::success(message),
        Err(e) => ApiResponse::error(e),
    }
}

// ========== Product Routes ==========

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
