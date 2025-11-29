mod mysql;
mod handlers;
mod models;
mod routes;
mod state;

use dotenvy::dotenv;
use tracing_subscriber;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    // Create DB pool
    let pool = mysql::mysql::create_pool().await?;
    let app_state = state::AppState { db: pool };

    // Create router
    let app = routes::create_router(app_state);

    let port: u16 = env::var("PORT").unwrap_or("3000".to_string()).parse().unwrap();
    let addr = format!("0.0.0.0:{}", port);

    tracing::info!("Server listening at http://{}", addr);

    axum::Server::bind(&addr.parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();

    Ok(())
}
