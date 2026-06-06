use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{Status, Task};

pub struct UpdateTaskChanges {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<Status>,
    pub due_at: Option<DateTime<Utc>>,
}

pub async fn create_task(
    pool: &PgPool,
    title: String,
    description: Option<String>,
    due_at: DateTime<Utc>,
) -> Result<Task, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        INSERT INTO tasks (title, description, status, due_at)
        VALUES ($1, $2, $3, $4)
        RETURNING id, title, description, status, due_at, created_at, updated_at
        "#,
    )
    .bind(title)
    .bind(description)
    .bind(Status::Todo)
    .bind(due_at)
    .fetch_one(pool)
    .await
}

pub async fn list_tasks(pool: &PgPool) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        SELECT id, title, description, status, due_at, created_at, updated_at
        FROM tasks
        ORDER BY due_at ASC, created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn get_task(pool: &PgPool, id: Uuid) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        SELECT id, title, description, status, due_at, created_at, updated_at
        FROM tasks
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn update_task(
    pool: &PgPool,
    id: Uuid,
    changes: UpdateTaskChanges,
) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        UPDATE tasks
        SET
            title = COALESCE($2, title),
            description = COALESCE($3, description),
            status = COALESCE($4, status),
            due_at = COALESCE($5, due_at),
            updated_at = now()
        WHERE id = $1
        RETURNING id, title, description, status, due_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(changes.title)
    .bind(changes.description)
    .bind(changes.status)
    .bind(changes.due_at)
    .fetch_optional(pool)
    .await
}

pub async fn delete_task(pool: &PgPool, id: Uuid) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM tasks
        WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
