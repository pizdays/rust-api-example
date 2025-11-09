mod test_helpers;

use rocket::local::blocking::Client;
use rocket::http::{Status, ContentType};
use serde_json::{json, Value};
use rust_api_tutorial::config::database::DatabaseConfig;
use rust_api_tutorial::repositories::{UserRepository, ProductRepository};
use rust_api_tutorial::services::{UserService, ProductService};
use rust_api_tutorial::routes;
use serial_test::serial;
use std::sync::Arc;

fn create_test_rocket() -> rocket::Rocket<rocket::Build> {
    let pool = test_helpers::setup_test_db();

    let user_repository = Arc::new(UserRepository::new(Some(pool.clone()), None));
    let product_repository = Arc::new(ProductRepository::new(Some(pool.clone()), None));

    let user_service = Arc::new(UserService::new(user_repository, false));
    let product_service = Arc::new(ProductService::new(product_repository, false));

    rocket::build()
        .manage(user_service)
        .manage(product_service)
        .mount("/api/v1", rocket::routes![
            routes::health_check,
            routes::create_user,
            routes::get_user,
            routes::list_users,
            routes::update_user,
            routes::delete_user,
            routes::create_product,
            routes::get_product,
            routes::list_products,
            routes::update_product,
            routes::delete_product,
        ])
}

#[cfg(test)]
mod api_health_tests {
    use super::*;

    #[test]
    #[serial]
    fn test_health_check() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");
        let response = client.get("/api/v1/health").dispatch();

        assert_eq!(response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        assert_eq!(body["status"], "ok");
    }
}

#[cfg(test)]
mod api_user_tests {
    use super::*;

    #[test]
    #[serial]
    fn test_create_user_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let user_data = json!({
            "email": "api@example.com",
            "username": "apiuser",
            "password": "password123",
            "full_name": "API User"
        });

        let response = client
            .post("/api/v1/users")
            .header(ContentType::JSON)
            .body(user_data.to_string())
            .dispatch();

        assert_eq!(response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        assert!(body["success"].is_object());
        assert_eq!(body["success"]["data"]["email"], "api@example.com");
        assert_eq!(body["success"]["data"]["username"], "apiuser");
    }

    #[test]
    #[serial]
    fn test_create_user_validation_error() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let invalid_user_data = json!({
            "email": "invalid-email",
            "username": "ab",  // ต่ำกว่า minimum length
            "password": "short", // ต่ำกว่า minimum length
        });

        let response = client
            .post("/api/v1/users")
            .header(ContentType::JSON)
            .body(invalid_user_data.to_string())
            .dispatch();

        assert_eq!(response.status(), Status::BadRequest);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        assert!(body["error"].is_object());
    }

    #[test]
    #[serial]
    fn test_get_user_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        // สร้าง user ก่อน
        let user_data = json!({
            "email": "get@example.com",
            "username": "getuser",
            "password": "password123"
        });

        let create_response = client
            .post("/api/v1/users")
            .header(ContentType::JSON)
            .body(user_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let user_id = create_body["success"]["data"]["id"].as_str().unwrap();

        // ดึงข้อมูล user
        let get_response = client
            .get(format!("/api/v1/users/{}", user_id))
            .dispatch();

        assert_eq!(get_response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&get_response.into_string().unwrap()).unwrap();
        assert_eq!(body["success"]["data"]["email"], "get@example.com");
    }

    #[test]
    #[serial]
    fn test_list_users_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        // สร้างหลาย users
        for i in 1..=3 {
            let user_data = json!({
                "email": format!("user{}@example.com", i),
                "username": format!("user{}", i),
                "password": "password123"
            });

            client
                .post("/api/v1/users")
                .header(ContentType::JSON)
                .body(user_data.to_string())
                .dispatch();
        }

        let response = client.get("/api/v1/users").dispatch();

        assert_eq!(response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        let users = body["success"]["data"].as_array().unwrap();
        assert!(users.len() >= 3);
    }

    #[test]
    #[serial]
    fn test_update_user_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        // สร้าง user
        let user_data = json!({
            "email": "old@example.com",
            "username": "olduser",
            "password": "password123",
            "full_name": "Old Name"
        });

        let create_response = client
            .post("/api/v1/users")
            .header(ContentType::JSON)
            .body(user_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let user_id = create_body["success"]["data"]["id"].as_str().unwrap();

        // อัพเดท user
        let update_data = json!({
            "email": "new@example.com",
            "full_name": "New Name"
        });

        let update_response = client
            .put(format!("/api/v1/users/{}", user_id))
            .header(ContentType::JSON)
            .body(update_data.to_string())
            .dispatch();

        assert_eq!(update_response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&update_response.into_string().unwrap()).unwrap();
        assert_eq!(body["success"]["data"]["email"], "new@example.com");
        assert_eq!(body["success"]["data"]["full_name"], "New Name");
    }

    #[test]
    #[serial]
    fn test_delete_user_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        // สร้าง user
        let user_data = json!({
            "email": "delete@example.com",
            "username": "deleteuser",
            "password": "password123"
        });

        let create_response = client
            .post("/api/v1/users")
            .header(ContentType::JSON)
            .body(user_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let user_id = create_body["success"]["data"]["id"].as_str().unwrap();

        // ลบ user
        let delete_response = client
            .delete(format!("/api/v1/users/{}", user_id))
            .dispatch();

        assert_eq!(delete_response.status(), Status::Ok);

        // ตรวจสอบว่าลบแล้ว
        let get_response = client
            .get(format!("/api/v1/users/{}", user_id))
            .dispatch();

        assert_eq!(get_response.status(), Status::BadRequest);
    }
}

#[cfg(test)]
mod api_product_tests {
    use super::*;

    #[test]
    #[serial]
    fn test_create_product_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let product_data = json!({
            "name": "Test Product",
            "description": "A test product",
            "price": 99.99,
            "stock_quantity": 10
        });

        let response = client
            .post("/api/v1/products")
            .header(ContentType::JSON)
            .body(product_data.to_string())
            .dispatch();

        assert_eq!(response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        assert_eq!(body["success"]["data"]["name"], "Test Product");
        assert_eq!(body["success"]["data"]["price"], 99.99);
    }

    #[test]
    #[serial]
    fn test_create_product_validation_error() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let invalid_product_data = json!({
            "name": "",  // Empty name
            "price": -10.0,  // Negative price
            "stock_quantity": -5  // Negative stock
        });

        let response = client
            .post("/api/v1/products")
            .header(ContentType::JSON)
            .body(invalid_product_data.to_string())
            .dispatch();

        assert_eq!(response.status(), Status::BadRequest);
    }

    #[test]
    #[serial]
    fn test_get_product_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let product_data = json!({
            "name": "Get Product",
            "price": 49.99,
            "stock_quantity": 5
        });

        let create_response = client
            .post("/api/v1/products")
            .header(ContentType::JSON)
            .body(product_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let product_id = create_body["success"]["data"]["id"].as_str().unwrap();

        let get_response = client
            .get(format!("/api/v1/products/{}", product_id))
            .dispatch();

        assert_eq!(get_response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&get_response.into_string().unwrap()).unwrap();
        assert_eq!(body["success"]["data"]["name"], "Get Product");
    }

    #[test]
    #[serial]
    fn test_list_products_with_pagination_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        // สร้างหลาย products
        for i in 1..=15 {
            let product_data = json!({
                "name": format!("Product {}", i),
                "price": i as f64 * 10.0,
                "stock_quantity": i
            });

            client
                .post("/api/v1/products")
                .header(ContentType::JSON)
                .body(product_data.to_string())
                .dispatch();
        }

        // ทดสอบ page 1
        let response = client
            .get("/api/v1/products?page=1&per_page=10")
            .dispatch();

        assert_eq!(response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
        let products = body["success"]["data"]["products"].as_array().unwrap();
        assert_eq!(products.len(), 10);
        assert_eq!(body["success"]["data"]["total"], 15);
        assert_eq!(body["success"]["data"]["page"], 1);

        // ทดสอบ page 2
        let response_page2 = client
            .get("/api/v1/products?page=2&per_page=10")
            .dispatch();

        let body_page2: Value = serde_json::from_str(&response_page2.into_string().unwrap()).unwrap();
        let products_page2 = body_page2["success"]["data"]["products"].as_array().unwrap();
        assert_eq!(products_page2.len(), 5);
    }

    #[test]
    #[serial]
    fn test_update_product_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let product_data = json!({
            "name": "Old Product",
            "description": "Old description",
            "price": 100.0,
            "stock_quantity": 5
        });

        let create_response = client
            .post("/api/v1/products")
            .header(ContentType::JSON)
            .body(product_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let product_id = create_body["success"]["data"]["id"].as_str().unwrap();

        let update_data = json!({
            "name": "Updated Product",
            "price": 150.0,
            "stock_quantity": 10
        });

        let update_response = client
            .put(format!("/api/v1/products/{}", product_id))
            .header(ContentType::JSON)
            .body(update_data.to_string())
            .dispatch();

        assert_eq!(update_response.status(), Status::Ok);

        let body: Value = serde_json::from_str(&update_response.into_string().unwrap()).unwrap();
        assert_eq!(body["success"]["data"]["name"], "Updated Product");
        assert_eq!(body["success"]["data"]["price"], 150.0);
    }

    #[test]
    #[serial]
    fn test_delete_product_api() {
        let client = Client::tracked(create_test_rocket()).expect("valid rocket instance");

        let product_data = json!({
            "name": "Delete Product",
            "price": 20.0,
            "stock_quantity": 1
        });

        let create_response = client
            .post("/api/v1/products")
            .header(ContentType::JSON)
            .body(product_data.to_string())
            .dispatch();

        let create_body: Value = serde_json::from_str(&create_response.into_string().unwrap()).unwrap();
        let product_id = create_body["success"]["data"]["id"].as_str().unwrap();

        let delete_response = client
            .delete(format!("/api/v1/products/{}", product_id))
            .dispatch();

        assert_eq!(delete_response.status(), Status::Ok);

        // ตรวจสอบว่าลบแล้ว
        let get_response = client
            .get(format!("/api/v1/products/{}", product_id))
            .dispatch();

        assert_eq!(get_response.status(), Status::BadRequest);
    }
}
