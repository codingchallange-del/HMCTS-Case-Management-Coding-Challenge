use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::{Status, Task};
use crate::tasks::{repository, validation};

pub struct CreateTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub due_at: DateTime<Utc>,
}

pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<Status>,
    pub due_at: Option<DateTime<Utc>>,
}

pub async fn create_task(pool: &PgPool, input: CreateTaskInput) -> Result<Task, AppError> {
    let title = validation::validate_required_title(&input.title)?;
    validation::validate_optional_description(input.description.as_deref())?;

    repository::create_task(pool, title, input.description, input.due_at)
        .await
        .map_err(AppError::from)
}

pub async fn list_tasks(pool: &PgPool) -> Result<Vec<Task>, AppError> {
    repository::list_tasks(pool).await.map_err(AppError::from)
}

pub async fn get_task(pool: &PgPool, id: Uuid) -> Result<Task, AppError> {
    let task = repository::get_task(pool, id)
        .await
        .map_err(AppError::from)?;
    task.ok_or_else(|| AppError::not_found("task"))
}

pub async fn update_task(
    pool: &PgPool,
    id: Uuid,
    input: UpdateTaskInput,
) -> Result<Task, AppError> {
    if input.title.is_none()
        && input.description.is_none()
        && input.status.is_none()
        && input.due_at.is_none()
    {
        return Err(AppError::bad_request("at least one field must be provided"));
    }

    let title = validation::validate_optional_title(input.title.as_deref())?;
    validation::validate_optional_description(input.description.as_deref())?;

    let task = repository::update_task(
        pool,
        id,
        repository::UpdateTaskChanges {
            title,
            description: input.description,
            status: input.status,
            due_at: input.due_at,
        },
    )
    .await
    .map_err(AppError::from)?;

    task.ok_or_else(|| AppError::not_found("task"))
}

pub async fn delete_task(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let rows_affected = repository::delete_task(pool, id)
        .await
        .map_err(AppError::from)?;
    if rows_affected == 0 {
        return Err(AppError::not_found("task"));
    }
    Ok(())
}
