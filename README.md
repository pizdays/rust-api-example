# Rust API Tutorial

โปรเจค Rust API ที่มี Clean Architecture โดยใช้ Rocket Framework และ Diesel ORM พร้อมรองรับหลาย Database

## สถาปัตยกรรม (Architecture)

โปรเจคนี้ใช้ Clean Architecture แบ่งเป็น layers ดังนี้:

```
src/
├── models/          # Database Models (SQL & MongoDB)
├── dto/             # Request/Response DTOs (Data Transfer Objects)
├── repositories/    # Database Access Layer
├── services/        # Business Logic Layer
├── routes/          # API Routes/Controllers
├── config/          # Configuration & Database Setup
└── utils/           # Utility Functions
```

### Layer Responsibilities

1. **Models**: โครงสร้างข้อมูลที่ใช้กับ database
2. **DTOs**: แยก request/response จาก database models เพื่อความยืดหยุ่น
3. **Repositories**: จัดการการเข้าถึง database (CRUD operations)
4. **Services**: Business logic และ data transformation
5. **Routes**: HTTP endpoints และ request validation

## เทคโนโลยีที่ใช้

- **Rocket 0.5**: Web framework สำหรับ Rust
- **Diesel 2.1**: Type-safe ORM สำหรับ SQL databases
- **MongoDB Driver**: สำหรับ NoSQL database
- **Serde**: Serialization/Deserialization
- **Validator**: Request validation

## รองรับ Databases

- PostgreSQL
- MySQL
- SQLite
- MongoDB

## การติดตั้ง

### 1. ติดตั้ง Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. ติดตั้ง Database Drivers

#### สำหรับ PostgreSQL:
```bash
# macOS
brew install postgresql

# Ubuntu
sudo apt-get install libpq-dev
```

#### สำหรับ MySQL:
```bash
# macOS
brew install mysql

# Ubuntu
sudo apt-get install libmysqlclient-dev
```

#### สำหรับ SQLite:
```bash
# macOS
brew install sqlite3

# Ubuntu
sudo apt-get install libsqlite3-dev
```

### 3. ติดตั้ง Diesel CLI

```bash
cargo install diesel_cli --no-default-features --features "postgres mysql sqlite"
```

## การตั้งค่า

### 1. คัดลอกไฟล์ environment

```bash
cp .env.example .env
```

### 2. แก้ไขไฟล์ .env

```bash
# เลือก database ที่ต้องการใช้
DEFAULT_DATABASE=sqlite

# SQLite (ง่ายที่สุดสำหรับเริ่มต้น)
SQLITE_URL=./database.sqlite

# PostgreSQL
POSTGRES_URL=postgresql://username:password@localhost/rust_api_db

# MySQL
MYSQL_URL=mysql://username:password@localhost/rust_api_db

# MongoDB
MONGODB_URI=mongodb://localhost:27017
MONGODB_DATABASE=rust_api_db
```

### 3. สร้าง Database

#### สำหรับ SQLite:
```bash
sqlite3 database.sqlite < migrations/sqlite_init.sql
```

#### สำหรับ PostgreSQL:
```bash
# สร้าง database
createdb rust_api_db

# รัน migration
psql rust_api_db < migrations/postgres/up.sql
```

#### สำหรับ MySQL:
```bash
# สร้าง database
mysql -u root -p -e "CREATE DATABASE rust_api_db;"

# รัน migration
mysql -u root -p rust_api_db < migrations/mysql/up.sql
```

#### สำหรับ MongoDB:
MongoDB จะสร้าง database และ collections อัตโนมัติเมื่อ insert data ครั้งแรก

## การรันโปรเจค

### Development Mode

```bash
cargo run
```

### Release Mode

```bash
cargo build --release
./target/release/rust-api-tutorial
```

Server จะรันที่ `http://localhost:8000`

## API Endpoints

### Health Check

```bash
GET /api/v1/health
```

### Users

```bash
# สร้าง user ใหม่
POST /api/v1/users
Content-Type: application/json
{
  "email": "user@example.com",
  "username": "johndoe",
  "password": "password123",
  "full_name": "John Doe"
}

# ดึงข้อมูล user
GET /api/v1/users/{user_id}

# ดึงรายการ users ทั้งหมด
GET /api/v1/users

# อัพเดท user
PUT /api/v1/users/{user_id}
Content-Type: application/json
{
  "email": "newemail@example.com",
  "full_name": "John Updated"
}

# ลบ user
DELETE /api/v1/users/{user_id}
```

### Products

```bash
# สร้าง product ใหม่
POST /api/v1/products
Content-Type: application/json
{
  "name": "Product Name",
  "description": "Product Description",
  "price": 99.99,
  "stock_quantity": 100
}

# ดึงข้อมูล product
GET /api/v1/products/{product_id}

# ดึงรายการ products (with pagination)
GET /api/v1/products?page=1&per_page=10

# อัพเดท product
PUT /api/v1/products/{product_id}
Content-Type: application/json
{
  "name": "Updated Name",
  "price": 149.99,
  "stock_quantity": 50
}

# ลบ product
DELETE /api/v1/products/{product_id}
```

## การทดสอบ API ด้วย curl

### ตัวอย่างการสร้าง User:

```bash
curl -X POST http://localhost:8000/api/v1/users \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "username": "testuser",
    "password": "password123",
    "full_name": "Test User"
  }'
```

### ตัวอย่างการสร้าง Product:

```bash
curl -X POST http://localhost:8000/api/v1/products \
  -H "Content-Type: application/json" \
  -d '{
    "name": "MacBook Pro",
    "description": "Apple MacBook Pro 16-inch",
    "price": 2499.99,
    "stock_quantity": 10
  }'
```

## โครงสร้างการตอบกลับ (Response Format)

### Success Response

```json
{
  "success": {
    "data": { ... },
    "message": "Operation successful"
  }
}
```

### Error Response

```json
{
  "error": {
    "error": "Error message",
    "details": ["Detail 1", "Detail 2"]
  }
}
```

## Clean Architecture Benefits

1. **แยก Concerns**: แต่ละ layer มีหน้าที่ชัดเจน
2. **ง่ายต่อการทดสอบ**: สามารถ mock แต่ละ layer ได้
3. **ยืดหยุ่น**: เปลี่ยน database หรือ framework ได้โดยไม่กระทบ business logic
4. **แยก DTO จาก Models**: Request/Response ไม่ผูกติดกับ database structure

## การทดสอบ (Testing)

โปรเจคนี้มี unit tests และ integration tests ครบถ้วนทั้ง 3 layers:

### โครงสร้าง Tests

```
tests/
├── test_helpers.rs           # Test utilities
├── repository_tests.rs       # Repository layer tests
├── service_tests.rs          # Service layer tests
├── api_tests.rs              # API integration tests
└── dto_validation_tests.rs   # DTO validation tests
```

### รัน Tests ทั้งหมด

```bash
cargo test
```

### รัน Tests แต่ละชุด

```bash
# Repository tests
cargo test --test repository_tests

# Service tests
cargo test --test service_tests

# API integration tests
cargo test --test api_tests

# DTO validation tests
cargo test --test dto_validation_tests
```

### รัน Test แบบ Verbose

```bash
cargo test -- --nocapture
```

### รัน Test เฉพาะ function

```bash
cargo test test_create_user
```

### Test Coverage

Tests ครอบคลุม:

#### 1. Repository Layer Tests
- ✅ สร้าง User/Product
- ✅ ค้นหา User/Product (by ID, username, email)
- ✅ แสดงรายการ User/Product
- ✅ อัพเดท User/Product
- ✅ ลบ User/Product
- ✅ Pagination สำหรับ Products
- ✅ Error handling (not found, duplicate)

#### 2. Service Layer Tests
- ✅ Business logic สำหรับ Users
- ✅ Business logic สำหรับ Products
- ✅ Data transformation (Models → DTOs)
- ✅ Password hashing
- ✅ Error handling

#### 3. API Integration Tests
- ✅ Health check endpoint
- ✅ CRUD operations ทั้งหมด
- ✅ Request validation
- ✅ Response format
- ✅ HTTP status codes
- ✅ Pagination

#### 4. DTO Validation Tests
- ✅ Email validation
- ✅ Username length validation
- ✅ Password strength validation
- ✅ Product price validation
- ✅ Stock quantity validation

### ตัวอย่าง Test Results

```bash
$ cargo test

running 45 tests
test api_health_tests::test_health_check ... ok
test api_user_tests::test_create_user_api ... ok
test api_user_tests::test_create_user_validation_error ... ok
test api_user_tests::test_get_user_api ... ok
test api_user_tests::test_list_users_api ... ok
test api_user_tests::test_update_user_api ... ok
test api_user_tests::test_delete_user_api ... ok
test api_product_tests::test_create_product_api ... ok
test api_product_tests::test_list_products_with_pagination_api ... ok
test repository_tests::user_repository_tests::test_create_user ... ok
test repository_tests::user_repository_tests::test_find_user_by_id ... ok
test service_tests::user_service_tests::test_create_user_service ... ok
test dto_validation_tests::user_dto_validation_tests::test_valid_create_user_request ... ok
test dto_validation_tests::product_dto_validation_tests::test_product_negative_price ... ok
...

test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### หมายเหตุสำหรับ Tests

1. **In-Memory Database**: Tests ใช้ SQLite in-memory database เพื่อความเร็ว
2. **Serial Tests**: ใช้ `#[serial]` เพื่อป้องกัน race conditions
3. **Cleanup**: แต่ละ test ทำ cleanup หลังเสร็จสิ้น
4. **Isolation**: Tests แต่ละตัวเป็นอิสระจากกัน

## การพัฒนาต่อ

### เพิ่ม Authentication

1. เพิ่ม JWT token generation ใน `utils/`
2. สร้าง middleware สำหรับ authentication
3. เพิ่ม guard ใน routes

### เพิ่ม Logging

```rust
log::info!("User created: {}", user.id);
log::error!("Failed to create user: {}", error);
```

### Best Practices for Testing

1. **Test Naming**: ใช้ชื่อที่อธิบายสิ่งที่ทดสอบชัดเจน
2. **AAA Pattern**: Arrange, Act, Assert
3. **One Assertion**: แต่ละ test ควรทดสอบสิ่งเดียว
4. **Test Edge Cases**: ทดสอบ boundary conditions และ error cases

## ทรัพยากรเพิ่มเติม

- [Rocket Documentation](https://rocket.rs/)
- [Diesel Documentation](https://diesel.rs/)
- [MongoDB Rust Driver](https://www.mongodb.com/docs/drivers/rust/)
- [Rust Book](https://doc.rust-lang.org/book/)

## License

MIT License
