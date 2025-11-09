use rocket::response::{self, Responder};
use rocket::serde::json::Json;
use rocket::{Request, Response};
use rocket::http::{Status, ContentType};
use serde::Serialize;
use std::io::Cursor;

// Generic API Response wrapper
#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ApiResponse<T> {
    Success(SuccessResponse<T>),
    Error(ErrorResponse),
}

#[derive(Debug, Serialize)]
pub struct SuccessResponse<T> {
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<String>>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        ApiResponse::Success(SuccessResponse {
            data,
            message: None,
        })
    }

    pub fn success_with_message(data: T, message: String) -> Self {
        ApiResponse::Success(SuccessResponse {
            data,
            message: Some(message),
        })
    }

    pub fn error(error: String) -> ApiResponse<()> {
        ApiResponse::Error(ErrorResponse {
            error,
            details: None,
        })
    }

    pub fn error_with_details(error: String, details: Vec<String>) -> ApiResponse<()> {
        ApiResponse::Error(ErrorResponse {
            error,
            details: Some(details),
        })
    }
}

// Implement Responder for ApiResponse
impl<'r, T: Serialize> Responder<'r, 'static> for ApiResponse<T> {
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'static> {
        let (status, body) = match &self {
            ApiResponse::Success(_) => (Status::Ok, serde_json::to_string(&self).unwrap()),
            ApiResponse::Error(_) => (Status::BadRequest, serde_json::to_string(&self).unwrap()),
        };

        Response::build()
            .status(status)
            .header(ContentType::JSON)
            .sized_body(body.len(), Cursor::new(body))
            .ok()
    }
}
