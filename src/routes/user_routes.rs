use crate::dto::{ApiResponse, CreateUserRequest, UpdateUserRequest, UserResponse};
use crate::services::UserService;
use rocket::serde::json::Json;
use rocket::{State, delete, get, post, put};
use std::sync::Arc;
use validator::Validate;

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
