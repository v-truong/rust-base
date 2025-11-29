use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::Row;
use uuid::Uuid;

use crate::models::user::{CreateUser, UpdateUser, User};
use crate::state::AppState;

pub async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    let users = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users ORDER BY name"
    )
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?;

    Ok(Json(users))
}

pub async fn get_user(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<User>, (StatusCode, String)> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users WHERE id = ?"
    )
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(not_found)?;

    Ok(Json(user))
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), (StatusCode, String)> {
    let id = Uuid::new_v4().to_string();

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (id, name, email) VALUES (?, ?, ?)
         RETURNING id, name, email"
    )
        .bind(id)
        .bind(input.name)
        .bind(input.email)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn update_user(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(input): Json<UpdateUser>,
) -> Result<Json<User>, (StatusCode, String)> {
    // Lấy bản ghi cũ
    let old = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users WHERE id = ?"
    )
        .bind(&id)
        .fetch_one(&state.db)
        .await
        .map_err(not_found)?;

    let new_name = input.name.unwrap_or(old.name);
    let new_email = input.email.unwrap_or(old.email);

    let updated = sqlx::query_as::<_, User>(
        "UPDATE users SET name = ?, email = ?
         WHERE id = ?
         RETURNING id, name, email"
    )
        .bind(new_name)
        .bind(new_email)
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;

    Ok(Json(updated))
}

pub async fn delete_user(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<StatusCode, (StatusCode, String)> {
    let res = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;

    if res.rows_affected() == 0 {
        return Err(not_found("User not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}

fn internal_error<E: std::fmt::Display>(err: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

fn not_found<E: std::fmt::Display>(err: E) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, err.to_string())
}
