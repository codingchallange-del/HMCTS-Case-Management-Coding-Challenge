// Uses utoipa to generate a single OpenAPI document from the annotated handlers
// and schema-derived types, then serializes it to JSON.

use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "HMCTS Challenge Task API",
        version = "0.1.0",
        description = "Simple task management API for caseworkers."
    ),
    paths(
        crate::routes::health::health,
        crate::routes::tasks::create_task,
        crate::routes::tasks::list_tasks,
        crate::routes::tasks::get_task,
        crate::routes::tasks::update_task,
        crate::routes::tasks::delete_task
    ),
    components(schemas(
        crate::routes::health::HealthResponse,
        crate::errors::ErrorResponse,
        crate::models::Task,
        crate::models::Status,
        crate::routes::tasks::CreateTaskRequest,
        crate::routes::tasks::UpdateTaskRequest
    ))
)]
pub struct ApiDoc;
