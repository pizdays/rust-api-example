mod test_helpers;

use rust_api_tutorial::models::user::NewUser;
use rust_api_tutorial::repositories::UserRepository;
use serial_test::serial;

#[cfg(test)]
mod user_repository_tests {
    use super::*;
    use test_helpers::*;

    #[test]
    #[serial]
    fn test_create_user() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let new_user = NewUser {
            email: "test@example.com".to_string(),
            username: "testuser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: Some("Test User".to_string()),
        };

        let result = repo.create_sql(new_user);
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.email, "test@example.com");
        assert_eq!(user.username, "testuser");
        assert_eq!(user.full_name, Some("Test User".to_string()));

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_find_user_by_id() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        // สร้าง user ก่อน
        let new_user = NewUser {
            email: "find@example.com".to_string(),
            username: "finduser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: None,
        };

        let created_user = repo.create_sql(new_user).unwrap();

        // ค้นหา user
        let result = repo.find_by_id_sql(created_user.id);
        assert!(result.is_ok());

        let found_user = result.unwrap();
        assert_eq!(found_user.id, created_user.id);
        assert_eq!(found_user.email, "find@example.com");

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_find_user_by_username() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let new_user = NewUser {
            email: "username@example.com".to_string(),
            username: "uniqueuser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: None,
        };

        repo.create_sql(new_user).unwrap();

        let result = repo.find_by_username_sql("uniqueuser");
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.username, "uniqueuser");

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_find_user_by_email() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let new_user = NewUser {
            email: "unique@example.com".to_string(),
            username: "emailuser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: None,
        };

        repo.create_sql(new_user).unwrap();

        let result = repo.find_by_email_sql("unique@example.com");
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.email, "unique@example.com");

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_list_all_users() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        // สร้าง users หลายคน
        for i in 1..=3 {
            let new_user = NewUser {
                email: format!("user{}@example.com", i),
                username: format!("user{}", i),
                password_hash: "hashed_password".to_string(),
                full_name: Some(format!("User {}", i)),
            };
            repo.create_sql(new_user).unwrap();
        }

        let result = repo.list_all_sql();
        assert!(result.is_ok());

        let users = result.unwrap();
        assert_eq!(users.len(), 3);

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_update_user() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let new_user = NewUser {
            email: "old@example.com".to_string(),
            username: "updateuser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: Some("Old Name".to_string()),
        };

        let created_user = repo.create_sql(new_user).unwrap();

        // อัพเดท user
        let result = repo.update_sql(
            created_user.id,
            Some("new@example.com".to_string()),
            Some("New Name".to_string()),
        );

        assert!(result.is_ok());

        let updated_user = result.unwrap();
        assert_eq!(updated_user.email, "new@example.com");
        assert_eq!(updated_user.full_name, Some("New Name".to_string()));

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_delete_user() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let new_user = NewUser {
            email: "delete@example.com".to_string(),
            username: "deleteuser".to_string(),
            password_hash: "hashed_password".to_string(),
            full_name: None,
        };

        let created_user = repo.create_sql(new_user).unwrap();

        // ลบ user
        let result = repo.delete_sql(created_user.id);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);

        // ตรวจสอบว่าลบแล้ว
        let find_result = repo.find_by_id_sql(created_user.id);
        assert!(find_result.is_err());

        cleanup_users(&pool);
    }

    #[test]
    #[serial]
    fn test_delete_nonexistent_user() {
        let pool = setup_test_db();
        let repo = UserRepository::new(Some(pool.clone()), None);

        let result = repo.delete_sql(99999);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);

        cleanup_users(&pool);
    }
}

use rust_api_tutorial::models::product::NewProduct;
use rust_api_tutorial::repositories::ProductRepository;

#[cfg(test)]
mod product_repository_tests {
    use super::*;
    use test_helpers::*;

    #[test]
    #[serial]
    fn test_create_product() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        let new_product = NewProduct {
            name: "Test Product".to_string(),
            description: Some("A test product".to_string()),
            price: 99.99,
            stock_quantity: 10,
        };

        let result = repo.create_sql(new_product);
        assert!(result.is_ok());

        let product = result.unwrap();
        assert_eq!(product.name, "Test Product");
        assert_eq!(product.price, 99.99);
        assert_eq!(product.stock_quantity, 10);

        cleanup_products(&pool);
    }

    #[test]
    #[serial]
    fn test_find_product_by_id() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        let new_product = NewProduct {
            name: "Find Product".to_string(),
            description: None,
            price: 49.99,
            stock_quantity: 5,
        };

        let created_product = repo.create_sql(new_product).unwrap();

        let result = repo.find_by_id_sql(created_product.id);
        assert!(result.is_ok());

        let found_product = result.unwrap();
        assert_eq!(found_product.id, created_product.id);
        assert_eq!(found_product.name, "Find Product");

        cleanup_products(&pool);
    }

    #[test]
    #[serial]
    fn test_list_products_with_pagination() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        // สร้างหลาย products
        for i in 1..=15 {
            let new_product = NewProduct {
                name: format!("Product {}", i),
                description: None,
                price: i as f64 * 10.0,
                stock_quantity: i,
            };
            repo.create_sql(new_product).unwrap();
        }

        // ทดสอบ pagination
        let result = repo.list_all_sql(10, 0);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 10);

        let result_page2 = repo.list_all_sql(10, 10);
        assert!(result_page2.is_ok());
        assert_eq!(result_page2.unwrap().len(), 5);

        cleanup_products(&pool);
    }

    #[test]
    #[serial]
    fn test_count_products() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        for i in 1..=7 {
            let new_product = NewProduct {
                name: format!("Product {}", i),
                description: None,
                price: 10.0,
                stock_quantity: 1,
            };
            repo.create_sql(new_product).unwrap();
        }

        let result = repo.count_sql();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 7);

        cleanup_products(&pool);
    }

    #[test]
    #[serial]
    fn test_update_product() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        let new_product = NewProduct {
            name: "Old Product".to_string(),
            description: Some("Old description".to_string()),
            price: 100.0,
            stock_quantity: 5,
        };

        let created_product = repo.create_sql(new_product).unwrap();

        let result = repo.update_sql(
            created_product.id,
            Some("Updated Product".to_string()),
            Some("New description".to_string()),
            Some(150.0),
            Some(10),
        );

        assert!(result.is_ok());

        let updated_product = result.unwrap();
        assert_eq!(updated_product.name, "Updated Product");
        assert_eq!(updated_product.price, 150.0);
        assert_eq!(updated_product.stock_quantity, 10);

        cleanup_products(&pool);
    }

    #[test]
    #[serial]
    fn test_delete_product() {
        let pool = setup_test_db();
        let repo = ProductRepository::new(Some(pool.clone()), None);

        let new_product = NewProduct {
            name: "Delete Product".to_string(),
            description: None,
            price: 20.0,
            stock_quantity: 1,
        };

        let created_product = repo.create_sql(new_product).unwrap();

        let result = repo.delete_sql(created_product.id);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);

        let find_result = repo.find_by_id_sql(created_product.id);
        assert!(find_result.is_err());

        cleanup_products(&pool);
    }
}
