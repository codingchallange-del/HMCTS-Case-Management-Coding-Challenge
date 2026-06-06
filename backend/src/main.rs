// Import the necessary modules
mod config;
mod db;
mod errors;
mod models;
mod openapi;
mod routes;
mod tasks;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let cfg = config::Config::from_env()?;

    let pool = db::create_pool(&cfg.database_url).await?;
    db::run_migrations(&pool).await?;

    let app = routes::router(pool);

    let listener = tokio::net::TcpListener::bind(cfg.addr()).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
