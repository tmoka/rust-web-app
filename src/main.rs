use axum::{Json, Router, extract::State, routing::get};

use serde::Serialize;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};
use std::env;

#[derive(Serialize, sqlx::FromRow)]
struct User {
    id: uuid::Uuid,
    email: String,
    password_hash: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[tokio::main]
async fn main() {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("データベースへの接続に失敗しました");
    let app = Router::new()
        .route("/", get(root))
        .route("/users", get(get_users))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("サーバーが起動しました：http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn get_users(State(pool): State<Pool<Postgres>>) -> Result<Json<Vec<User>>, String> {
    let users = sqlx::query_as!(
        User,
        "SELECT id, email, password_hash, created_at FROM users"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e:sqlx::Error| e.to_string())?;

    Ok(Json(users))
}
