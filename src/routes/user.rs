use axum::{
    Router,
    routing::{get, post, put, delete},
};
use crate::handlers::user_handler;
use crate::state::AppState;

pub fn user_routes(state: AppState) -> Router {
    Router::new()
        .route("/", get(user_handler::list_users).post(user_handler::create_user))
        .route("/:id",
               get(user_handler::get_user)
                   .put(user_handler::update_user)
                   .delete(user_handler::delete_user)
        )
        .with_state(state)
}
