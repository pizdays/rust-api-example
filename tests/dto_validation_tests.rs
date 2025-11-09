use rust_api_tutorial::dto::{CreateUserRequest, UpdateUserRequest, CreateProductRequest, UpdateProductRequest};
use validator::Validate;

#[cfg(test)]
mod user_dto_validation_tests {
    use super::*;

    #[test]
    fn test_valid_create_user_request() {
        let request = CreateUserRequest {
            email: "valid@example.com".to_string(),
            username: "validuser".to_string(),
            password: "password123".to_string(),
            full_name: Some("Valid User".to_string()),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_invalid_email() {
        let request = CreateUserRequest {
            email: "invalid-email".to_string(),
            username: "validuser".to_string(),
            password: "password123".to_string(),
            full_name: None,
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("email"));
    }

    #[test]
    fn test_username_too_short() {
        let request = CreateUserRequest {
            email: "valid@example.com".to_string(),
            username: "ab".to_string(), // ต่ำกว่า 3 characters
            password: "password123".to_string(),
            full_name: None,
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("username"));
    }

    #[test]
    fn test_username_too_long() {
        let request = CreateUserRequest {
            email: "valid@example.com".to_string(),
            username: "a".repeat(51), // เกิน 50 characters
            password: "password123".to_string(),
            full_name: None,
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_password_too_short() {
        let request = CreateUserRequest {
            email: "valid@example.com".to_string(),
            username: "validuser".to_string(),
            password: "short".to_string(), // ต่ำกว่า 8 characters
            full_name: None,
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("password"));
    }

    #[test]
    fn test_full_name_too_long() {
        let request = CreateUserRequest {
            email: "valid@example.com".to_string(),
            username: "validuser".to_string(),
            password: "password123".to_string(),
            full_name: Some("a".repeat(101)), // เกิน 100 characters
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_valid_update_user_request() {
        let request = UpdateUserRequest {
            email: Some("newemail@example.com".to_string()),
            full_name: Some("New Name".to_string()),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_update_user_invalid_email() {
        let request = UpdateUserRequest {
            email: Some("invalid-email".to_string()),
            full_name: None,
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_update_user_empty_fields() {
        let request = UpdateUserRequest {
            email: None,
            full_name: None,
        };

        // ควรจะ valid แม้ว่า fields จะเป็น None
        assert!(request.validate().is_ok());
    }
}

#[cfg(test)]
mod product_dto_validation_tests {
    use super::*;

    #[test]
    fn test_valid_create_product_request() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: Some("A valid product description".to_string()),
            price: 99.99,
            stock_quantity: 10,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_product_name_empty() {
        let request = CreateProductRequest {
            name: "".to_string(),
            description: None,
            price: 99.99,
            stock_quantity: 10,
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("name"));
    }

    #[test]
    fn test_product_name_too_long() {
        let request = CreateProductRequest {
            name: "a".repeat(201), // เกิน 200 characters
            description: None,
            price: 99.99,
            stock_quantity: 10,
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_product_description_too_long() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: Some("a".repeat(1001)), // เกิน 1000 characters
            price: 99.99,
            stock_quantity: 10,
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_product_negative_price() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: None,
            price: -10.0, // ราคาติดลบ
            stock_quantity: 10,
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("price"));
    }

    #[test]
    fn test_product_zero_price() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: None,
            price: 0.0, // ราคา 0 ควรจะ valid
            stock_quantity: 10,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_product_negative_stock() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: None,
            price: 99.99,
            stock_quantity: -5, // stock ติดลบ
        };

        let result = request.validate();
        assert!(result.is_err());

        let errors = result.unwrap_err();
        assert!(errors.field_errors().contains_key("stock_quantity"));
    }

    #[test]
    fn test_product_zero_stock() {
        let request = CreateProductRequest {
            name: "Valid Product".to_string(),
            description: None,
            price: 99.99,
            stock_quantity: 0, // stock 0 ควรจะ valid
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_valid_update_product_request() {
        let request = UpdateProductRequest {
            name: Some("Updated Product".to_string()),
            description: Some("Updated description".to_string()),
            price: Some(150.0),
            stock_quantity: Some(20),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_update_product_partial() {
        let request = UpdateProductRequest {
            name: Some("Updated Name".to_string()),
            description: None,
            price: None,
            stock_quantity: None,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_update_product_invalid_price() {
        let request = UpdateProductRequest {
            name: None,
            description: None,
            price: Some(-50.0), // ราคาติดลบ
            stock_quantity: None,
        };

        let result = request.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_update_product_invalid_stock() {
        let request = UpdateProductRequest {
            name: None,
            description: None,
            price: None,
            stock_quantity: Some(-10), // stock ติดลบ
        };

        let result = request.validate();
        assert!(result.is_err());
    }
}
