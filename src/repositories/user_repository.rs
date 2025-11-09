use crate::config::database::{SqlitePool};
use crate::models::{User, user::NewUser, user::MongoUser};
use crate::models::schema::sqlite::users;
use diesel::prelude::*;
use mongodb::{bson::doc, Database};
use std::sync::Arc;

pub struct UserRepository {
    sqlite_pool: Option<Arc<SqlitePool>>,
    mongodb: Option<Arc<Database>>,
}

impl UserRepository {
    pub fn new(sqlite_pool: Option<Arc<SqlitePool>>, mongodb: Option<Arc<Database>>) -> Self {
        Self {
            sqlite_pool,
            mongodb,
        }
    }

    // SQLite operations
    pub fn create_sql(&self, new_user: NewUser) -> Result<User, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        diesel::insert_into(users::table)
            .values(&new_user)
            .execute(&mut conn)?;

        users::table
            .order(users::id.desc())
            .first(&mut conn)
    }

    pub fn find_by_id_sql(&self, user_id: i32) -> Result<User, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        users::table.find(user_id).first(&mut conn)
    }

    pub fn find_by_username_sql(&self, username: &str) -> Result<User, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        users::table
            .filter(users::username.eq(username))
            .first(&mut conn)
    }

    pub fn find_by_email_sql(&self, email: &str) -> Result<User, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        users::table
            .filter(users::email.eq(email))
            .first(&mut conn)
    }

    pub fn list_all_sql(&self) -> Result<Vec<User>, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        users::table.load(&mut conn)
    }

    pub fn update_sql(&self, user_id: i32, email: Option<String>, full_name: Option<String>) -> Result<User, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        if let Some(email_val) = email {
            diesel::update(users::table.find(user_id))
                .set(users::email.eq(email_val))
                .execute(&mut conn)?;
        }

        if let Some(name_val) = full_name {
            diesel::update(users::table.find(user_id))
                .set(users::full_name.eq(name_val))
                .execute(&mut conn)?;
        }

        users::table.find(user_id).first(&mut conn)
    }

    pub fn delete_sql(&self, user_id: i32) -> Result<usize, diesel::result::Error> {
        let pool = self.sqlite_pool.as_ref()
            .ok_or(diesel::result::Error::NotFound)?;
        let mut conn = pool.get().unwrap();

        diesel::delete(users::table.find(user_id)).execute(&mut conn)
    }

    // MongoDB operations
    pub async fn create_mongo(&self, user: MongoUser) -> Result<MongoUser, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoUser>("users");
        let result = collection.insert_one(user.clone(), None).await?;

        let mut created_user = user;
        created_user.id = Some(result.inserted_id.as_object_id().unwrap());
        Ok(created_user)
    }

    pub async fn find_by_id_mongo(&self, id: &str) -> Result<Option<MongoUser>, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoUser>("users");
        let object_id = mongodb::bson::oid::ObjectId::parse_str(id)
            .map_err(|e| mongodb::error::Error::custom(e.to_string()))?;

        collection.find_one(doc! { "_id": object_id }, None).await
    }

    pub async fn find_by_username_mongo(&self, username: &str) -> Result<Option<MongoUser>, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoUser>("users");
        collection.find_one(doc! { "username": username }, None).await
    }

    pub async fn list_all_mongo(&self) -> Result<Vec<MongoUser>, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoUser>("users");
        let mut cursor = collection.find(None, None).await?;

        let mut users = Vec::new();
        while cursor.advance().await? {
            users.push(cursor.deserialize_current()?);
        }
        Ok(users)
    }

    pub async fn delete_mongo(&self, id: &str) -> Result<u64, mongodb::error::Error> {
        let db = self.mongodb.as_ref()
            .ok_or_else(|| mongodb::error::Error::custom("MongoDB not configured"))?;

        let collection = db.collection::<MongoUser>("users");
        let object_id = mongodb::bson::oid::ObjectId::parse_str(id)
            .map_err(|e| mongodb::error::Error::custom(e.to_string()))?;

        let result = collection.delete_one(doc! { "_id": object_id }, None).await?;
        Ok(result.deleted_count)
    }
}
