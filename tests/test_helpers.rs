use diesel::r2d2::{self, ConnectionManager};
use diesel::SqliteConnection;
use diesel::Connection;
use std::sync::Arc;

pub type TestPool = r2d2::Pool<ConnectionManager<SqliteConnection>>;

/// สร้าง in-memory SQLite database สำหรับทดสอบ
pub fn setup_test_db() -> Arc<TestPool> {
    let manager = ConnectionManager::<SqliteConnection>::new(":memory:");
    let pool = r2d2::Pool::builder()
        .max_size(1)
        .build(manager)
        .expect("Failed to create test pool");

    // สร้าง schema
    let mut conn = pool.get().unwrap();
    conn.execute_batch(
        r#"
        CREATE TABLE users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            email TEXT NOT NULL UNIQUE,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            full_name TEXT,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT,
            price REAL NOT NULL,
            stock_quantity INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .expect("Failed to create schema");

    Arc::new(pool)
}

/// ล้างข้อมูลในตาราง users
pub fn cleanup_users(pool: &TestPool) {
    let mut conn = pool.get().unwrap();
    conn.execute_batch("DELETE FROM users;")
        .expect("Failed to cleanup users");
}

/// ล้างข้อมูลในตาราง products
pub fn cleanup_products(pool: &TestPool) {
    let mut conn = pool.get().unwrap();
    conn.execute_batch("DELETE FROM products;")
        .expect("Failed to cleanup products");
}
