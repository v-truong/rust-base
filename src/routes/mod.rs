use axum::Router;

use crate::handlers::user_handler::user_routes;
use crate::state::AppState;

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .nest("/users", user_routes())
        .with_state(state)
}
