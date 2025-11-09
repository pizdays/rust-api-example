use crate::config::database::{SqlitePool};
use crate::models::{Product, product::NewProduct, product::MongoProduct};
use crate::models::schema::sqlite::products;
use diesel::prelude::*;
use mongodb::{bson::doc, Database};
use std::sync::Arc;

pub struct ProductRepository {
    sqlite_pool: Option<Arc<SqlitePool>>,
    mongodb: Option<Arc<Database>>,
}

impl ProductRepository {
    pub fn new(sqlite_pool: Option<Arc<SqlitePool>>, mongodb: Option<Arc<Database>>) -> Self {
        Self {
            sqlite_pool,
            mongodb,
        }
    }

    // SQLite operations
    pub fn create_sql(&self, new_product: NewProduct) -> Result<Product, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        diesel::insert_into(products::table)
            .values(&new_product)
            .execute(&mut conn)?;

        products::table
            .order(products::id.desc())
            .first(&mut conn)
    }

    pub fn find_by_id_sql(&self, product_id: i32) -> Result<Product, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        products::table.find(product_id).first(&mut conn)
    }

    pub fn list_all_sql(&self, limit: i64, offset: i64) -> Result<Vec<Product>, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        products::table
            .limit(limit)
            .offset(offset)
            .load(&mut conn)
    }

    pub fn count_sql(&self) -> Result<i64, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        products::table.count().get_result(&mut conn)
    }

    pub fn update_sql(
        &self,
        product_id: i32,
        name: Option<String>,
        description: Option<String>,
        price: Option<f64>,
        stock_quantity: Option<i32>,
    ) -> Result<Product, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        if let Some(name_val) = name {
            diesel::update(products::table.find(product_id))
                .set(products::name.eq(name_val))
                .execute(&mut conn)?;
        }

        if let Some(desc_val) = description {
            diesel::update(products::table.find(product_id))
                .set(products::description.eq(desc_val))
                .execute(&mut conn)?;
        }

        if let Some(price_val) = price {
            diesel::update(products::table.find(product_id))
                .set(products::price.eq(price_val))
                .execute(&mut conn)?;
        }

        if let Some(stock_val) = stock_quantity {
            diesel::update(products::table.find(product_id))
                .set(products::stock_quantity.eq(stock_val))
                .execute(&mut conn)?;
        }

        products::table.find(product_id).first(&mut conn)
    }

    pub fn delete_sql(&self, product_id: i32) -> Result<usize, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        diesel::delete(products::table.find(product_id)).execute(&mut conn)
    }

    // MongoDB operations
    pub async fn create_mongo(&self, product: MongoProduct) -> Result<MongoProduct, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoProduct>("products");
        let result = collection.insert_one(product.clone(), None).await?;

        let mut created_product = product;
        created_product.id = Some(result.inserted_id.as_object_id().unwrap());
        Ok(created_product)
    }

    pub async fn find_by_id_mongo(&self, id: &str) -> Result<Option<MongoProduct>, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoProduct>("products");
        let object_id = mongodb::bson::oid::ObjectId::parse_str(id)
            .map_err(|e| mongodb::error::Error::custom(e.to_string()))?;

        collection.find_one(doc! { "_id": object_id }, None).await
    }

    pub async fn list_all_mongo(&self, limit: i64, skip: u64) -> Result<Vec<MongoProduct>, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoProduct>("products");
        let options = mongodb::options::FindOptions::builder()
            .limit(limit)
            .skip(skip)
            .build();

        let mut cursor = collection.find(None, options).await?;

        let mut products = Vec::new();
        while cursor.advance().await? {
            products.push(cursor.deserialize_current()?);
        }
        Ok(products)
    }

    pub async fn count_mongo(&self) -> Result<u64, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoProduct>("products");
        collection.count_documents(None, None).await
    }

    pub async fn delete_mongo(&self, id: &str) -> Result<u64, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoProduct>("products");
        let object_id = mongodb::bson::oid::ObjectId::parse_str(id)
            .map_err(|e| mongodb::error::Error::custom(e.to_string()))?;

        let result = collection.delete_one(doc! { "_id": object_id }, None).await?;
        Ok(result.deleted_count)
    }
}
