// PostgreSQL Schema
#[cfg(feature = "postgres")]
pub mod pg {
    diesel::table! {
        users (id) {
            id -> Int4,
            email -> Varchar,
            username -> Varchar,
            password_hash -> Varchar,
            full_name -> Nullable<Varchar>,
            created_at -> Timestamp,
            updated_at -> Timestamp,
        }
    }

    diesel::table! {
        products (id) {
            id -> Int4,
            name -> Varchar,
            description -> Nullable<Text>,
            price -> Numeric,
            stock_quantity -> Int4,
            created_at -> Timestamp,
            updated_at -> Timestamp,
        }
    }

    diesel::allow_tables_to_appear_in_same_query!(users, products,);
}

// MySQL Schema
#[cfg(feature = "mysql")]
pub mod mysql {
    diesel::table! {
        users (id) {
            id -> Integer,
            email -> Varchar,
            username -> Varchar,
            password_hash -> Varchar,
            full_name -> Nullable<Varchar>,
            created_at -> Timestamp,
            updated_at -> Timestamp,
        }
    }

    diesel::table! {
        products (id) {
            id -> Integer,
            name -> Varchar,
            description -> Nullable<Text>,
            price -> Decimal,
            stock_quantity -> Integer,
            created_at -> Timestamp,
            updated_at -> Timestamp,
        }
    }

    diesel::allow_tables_to_appear_in_same_query!(users, products,);
}

// SQLite Schema
pub mod sqlite {
    diesel::table! {
        users (id) {
            id -> Integer,
            email -> Text,
            username -> Text,
            password_hash -> Text,
            full_name -> Nullable<Text>,
            created_at -> Text,
            updated_at -> Text,
        }
    }

    diesel::table! {
        products (id) {
            id -> Integer,
            name -> Text,
            description -> Nullable<Text>,
            price -> Double,
            stock_quantity -> Integer,
            created_at -> Text,
            updated_at -> Text,
        }
    }

    diesel::allow_tables_to_appear_in_same_query!(users, products,);
}
