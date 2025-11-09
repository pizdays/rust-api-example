mod test_helpers;

use rust_api_tutorial::dto::{CreateUserRequest, UpdateUserRequest, CreateProductRequest, UpdateProductRequest};
use rust_api_tutorial::repositories::{UserRepository, ProductRepository};
use rust_api_tutorial::services::{UserService, ProductService};
use serial_test::serial;
use std::sync::Arc;

#[cfg(test)]
mod user_service_tests {
    use super::*;
    use test_helpers::*;

    #[tokio::test]
    #[serial]
    async fn test_create_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        let request = CreateUserRequest {
            email: "service@example.com".to_string(),
            username: "serviceuser".to_string(),
            password: "password123".to_string(),
            full_name: Some("Service User".to_string()),
        };

        let result = service.create_user(request).await;
        assert!(result.is_ok());

        let user_response = result.unwrap();
        assert_eq!(user_response.email, "service@example.com");
        assert_eq!(user_response.username, "serviceuser");
        assert_eq!(user_response.full_name, Some("Service User".to_string()));

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        // สร้าง user ก่อน
        let request = CreateUserRequest {
            email: "get@example.com".to_string(),
            username: "getuser".to_string(),
            password: "password123".to_string(),
            full_name: None,
        };

        let created_user = service.create_user(request).await.unwrap();

        // ดึงข้อมูล user
        let result = service.get_user(&created_user.id).await;
        assert!(result.is_ok());

        let user_response = result.unwrap();
        assert_eq!(user_response.email, "get@example.com");

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_nonexistent_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        let result = service.get_user("99999").await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "User not found");

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_list_users_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        // สร้างหลาย users
        for i in 1..=3 {
            let request = CreateUserRequest {
                email: format!("user{}@example.com", i),
                username: format!("user{}", i),
                password: "password123".to_string(),
                full_name: Some(format!("User {}", i)),
            };
            service.create_user(request).await.unwrap();
        }

        let result = service.list_users().await;
        assert!(result.is_ok());

        let users = result.unwrap();
        assert_eq!(users.len(), 3);

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_update_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        // สร้าง user
        let create_request = CreateUserRequest {
            email: "old@example.com".to_string(),
            username: "olduser".to_string(),
            password: "password123".to_string(),
            full_name: Some("Old Name".to_string()),
        };

        let created_user = service.create_user(create_request).await.unwrap();

        // อัพเดท user
        let update_request = UpdateUserRequest {
            email: Some("new@example.com".to_string()),
            full_name: Some("New Name".to_string()),
        };

        let result = service.update_user(&created_user.id, update_request).await;
        assert!(result.is_ok());

        let updated_user = result.unwrap();
        assert_eq!(updated_user.email, "new@example.com");
        assert_eq!(updated_user.full_name, Some("New Name".to_string()));

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        // สร้าง user
        let request = CreateUserRequest {
            email: "delete@example.com".to_string(),
            username: "deleteuser".to_string(),
            password: "password123".to_string(),
            full_name: None,
        };

        let created_user = service.create_user(request).await.unwrap();

        // ลบ user
        let result = service.delete_user(&created_user.id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "User deleted successfully");

        // ตรวจสอบว่าลบแล้ว
        let get_result = service.get_user(&created_user.id).await;
        assert!(get_result.is_err());

        cleanup_users(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_nonexistent_user_service() {
        let pool = setup_test_db();
        let repo = Arc::new(UserRepository::new(Some(pool.clone()), None));
        let service = UserService::new(repo, false);

        let result = service.delete_user("99999").await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "User not found");

        cleanup_users(&pool);
    }
}

#[cfg(test)]
mod product_service_tests {
    use super::*;
    use test_helpers::*;

    #[tokio::test]
    #[serial]
    async fn test_create_product_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let request = CreateProductRequest {
            name: "Test Product".to_string(),
            description: Some("A test product".to_string()),
            price: 99.99,
            stock_quantity: 10,
        };

        let result = service.create_product(request).await;
        assert!(result.is_ok());

        let product_response = result.unwrap();
        assert_eq!(product_response.name, "Test Product");
        assert_eq!(product_response.price, 99.99);
        assert_eq!(product_response.stock_quantity, 10);

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_product_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let request = CreateProductRequest {
            name: "Get Product".to_string(),
            description: None,
            price: 49.99,
            stock_quantity: 5,
        };

        let created_product = service.create_product(request).await.unwrap();

        let result = service.get_product(&created_product.id).await;
        assert!(result.is_ok());

        let product_response = result.unwrap();
        assert_eq!(product_response.name, "Get Product");

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_nonexistent_product_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let result = service.get_product("99999").await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Product not found");

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_list_products_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        // สร้างหลาย products
        for i in 1..=15 {
            let request = CreateProductRequest {
                name: format!("Product {}", i),
                description: None,
                price: i as f64 * 10.0,
                stock_quantity: i,
            };
            service.create_product(request).await.unwrap();
        }

        // ทดสอบ pagination
        let result = service.list_products(1, 10).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.products.len(), 10);
        assert_eq!(response.total, 15);
        assert_eq!(response.page, 1);
        assert_eq!(response.per_page, 10);

        // ทดสอบ page 2
        let result_page2 = service.list_products(2, 10).await;
        assert!(result_page2.is_ok());

        let response_page2 = result_page2.unwrap();
        assert_eq!(response_page2.products.len(), 5);

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_update_product_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let create_request = CreateProductRequest {
            name: "Old Product".to_string(),
            description: Some("Old description".to_string()),
            price: 100.0,
            stock_quantity: 5,
        };

        let created_product = service.create_product(create_request).await.unwrap();

        let update_request = UpdateProductRequest {
            name: Some("Updated Product".to_string()),
            description: Some("New description".to_string()),
            price: Some(150.0),
            stock_quantity: Some(10),
        };

        let result = service.update_product(&created_product.id, update_request).await;
        assert!(result.is_ok());

        let updated_product = result.unwrap();
        assert_eq!(updated_product.name, "Updated Product");
        assert_eq!(updated_product.price, 150.0);
        assert_eq!(updated_product.stock_quantity, 10);

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_product_service() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let request = CreateProductRequest {
            name: "Delete Product".to_string(),
            description: None,
            price: 20.0,
            stock_quantity: 1,
        };

        let created_product = service.create_product(request).await.unwrap();

        let result = service.delete_product(&created_product.id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Product deleted successfully");

        let get_result = service.get_product(&created_product.id).await;
        assert!(get_result.is_err());

        cleanup_products(&pool);
    }

    #[tokio::test]
    #[serial]
    async fn test_product_price_validation() {
        let pool = setup_test_db();
        let repo = Arc::new(ProductRepository::new(Some(pool.clone()), None));
        let service = ProductService::new(repo, false);

        let request = CreateProductRequest {
            name: "Test Product".to_string(),
            description: None,
            price: 0.0,
            stock_quantity: 10,
        };

        let result = service.create_product(request).await;
        assert!(result.is_ok()); // ราคา 0 ควรจะ valid

        cleanup_products(&pool);
    }
}
