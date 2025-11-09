use crate::dto::{CreateProductRequest, UpdateProductRequest, ProductResponse, ProductListResponse};
use crate::models::product::{NewProduct, MongoProduct};
use crate::repositories::ProductRepository;
use std::sync::Arc;

pub struct ProductService {
    repository: Arc<ProductRepository>,
    use_mongodb: bool,
}

impl ProductService {
    pub fn new(repository: Arc<ProductRepository>, use_mongodb: bool) -> Self {
        Self {
            repository,
            use_mongodb,
        }
    }

    pub async fn create_product(&self, request: CreateProductRequest) -> Result<ProductResponse, String> {
        if self.use_mongodb {
            let mongo_product = MongoProduct {
                id: None,
                name: request.name,
                description: request.description,
                price: request.price,
                stock_quantity: request.stock_quantity,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };

            match self.repository.create_mongo(mongo_product).await {
                Ok(product) => Ok(ProductResponse {
                    id: product.id.unwrap().to_string(),
                    name: product.name,
                    description: product.description,
                    price: product.price,
                    stock_quantity: product.stock_quantity,
                    created_at: product.created_at.to_rfc3339(),
                    updated_at: product.updated_at.to_rfc3339(),
                }),
                Err(e) => Err(format!("Failed to create product: {}", e)),
            }
        } else {
            let new_product = NewProduct {
                name: request.name,
                description: request.description,
                price: request.price,
                stock_quantity: request.stock_quantity,
            };

            match self.repository.create_sql(new_product) {
                Ok(product) => Ok(ProductResponse {
                    id: product.id.to_string(),
                    name: product.name,
                    description: product.description,
                    price: product.price,
                    stock_quantity: product.stock_quantity,
                    created_at: product.created_at,
                    updated_at: product.updated_at,
                }),
                Err(e) => Err(format!("Failed to create product: {}", e)),
            }
        }
    }

    pub async fn get_product(&self, product_id: &str) -> Result<ProductResponse, String> {
        if self.use_mongodb {
            match self.repository.find_by_id_mongo(product_id).await {
                Ok(Some(product)) => Ok(ProductResponse {
                    id: product.id.unwrap().to_string(),
                    name: product.name,
                    description: product.description,
                    price: product.price,
                    stock_quantity: product.stock_quantity,
                    created_at: product.created_at.to_rfc3339(),
                    updated_at: product.updated_at.to_rfc3339(),
                }),
                Ok(None) => Err("Product not found".to_string()),
                Err(e) => Err(format!("Failed to fetch product: {}", e)),
            }
        } else {
            let id = product_id.parse::<i32>().map_err(|_| "Invalid product ID")?;
            match self.repository.find_by_id_sql(id) {
                Ok(product) => Ok(ProductResponse {
                    id: product.id.to_string(),
                    name: product.name,
                    description: product.description,
                    price: product.price,
                    stock_quantity: product.stock_quantity,
                    created_at: product.created_at,
                    updated_at: product.updated_at,
                }),
                Err(_) => Err("Product not found".to_string()),
            }
        }
    }

    pub async fn list_products(&self, page: i64, per_page: i64) -> Result<ProductListResponse, String> {
        let offset = (page - 1) * per_page;

        if self.use_mongodb {
            match self.repository.list_all_mongo(per_page, offset as u64).await {
                Ok(products) => {
                    let total = self.repository.count_mongo().await.unwrap_or(0) as i64;
                    Ok(ProductListResponse {
                        products: products
                            .into_iter()
                            .map(|product| ProductResponse {
                                id: product.id.unwrap().to_string(),
                                name: product.name,
                                description: product.description,
                                price: product.price,
                                stock_quantity: product.stock_quantity,
                                created_at: product.created_at.to_rfc3339(),
                                updated_at: product.updated_at.to_rfc3339(),
                            })
                            .collect(),
                        total,
                        page,
                        per_page,
                    })
                }
                Err(e) => Err(format!("Failed to fetch products: {}", e)),
            }
        } else {
            match self.repository.list_all_sql(per_page, offset) {
                Ok(products) => {
                    let total = self.repository.count_sql().unwrap_or(0);
                    Ok(ProductListResponse {
                        products: products
                            .into_iter()
                            .map(|product| ProductResponse {
                                id: product.id.to_string(),
                                name: product.name,
                                description: product.description,
                                price: product.price,
                                stock_quantity: product.stock_quantity,
                                created_at: product.created_at,
                                updated_at: product.updated_at,
                            })
                            .collect(),
                        total,
                        page,
                        per_page,
                    })
                }
                Err(e) => Err(format!("Failed to fetch products: {}", e)),
            }
        }
    }

    pub async fn update_product(&self, product_id: &str, request: UpdateProductRequest) -> Result<ProductResponse, String> {
        if self.use_mongodb {
            // MongoDB update implementation would go here
            Err("MongoDB update not implemented in this example".to_string())
        } else {
            let id = product_id.parse::<i32>().map_err(|_| "Invalid product ID")?;
            match self.repository.update_sql(
                id,
                request.name,
                request.description,
                request.price,
                request.stock_quantity,
            ) {
                Ok(product) => Ok(ProductResponse {
                    id: product.id.to_string(),
                    name: product.name,
                    description: product.description,
                    price: product.price,
                    stock_quantity: product.stock_quantity,
                    created_at: product.created_at,
                    updated_at: product.updated_at,
                }),
                Err(e) => Err(format!("Failed to update product: {}", e)),
            }
        }
    }

    pub async fn delete_product(&self, product_id: &str) -> Result<String, String> {
        if self.use_mongodb {
            match self.repository.delete_mongo(product_id).await {
                Ok(count) if count > 0 => Ok("Product deleted successfully".to_string()),
                Ok(_) => Err("Product not found".to_string()),
                Err(e) => Err(format!("Failed to delete product: {}", e)),
            }
        } else {
            let id = product_id.parse::<i32>().map_err(|_| "Invalid product ID")?;
            match self.repository.delete_sql(id) {
                Ok(count) if count > 0 => Ok("Product deleted successfully".to_string()),
                Ok(_) => Err("Product not found".to_string()),
                Err(e) => Err(format!("Failed to delete product: {}", e)),
            }
        }
    }
}
