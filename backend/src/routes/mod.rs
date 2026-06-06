pub mod health;
pub mod tasks;

use axum::{Router, routing::get};
use sqlx::PgPool;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::openapi;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .merge(tasks::routes())
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/swagger-ui/openapi.json", openapi::ApiDoc::openapi()),
        )
        .with_state(pool)
}
