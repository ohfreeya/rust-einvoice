use axum::{Router, middleware::from_fn};
use crate::middleware::token_auth::authenticate;
use crate::routes;

pub fn create_app() -> Router {
    let invoice_route = routes::einvoice::get_invoice_route();
    axum::Router::new()
        .nest("/invoice", invoice_route)
        // INFO: 加上 token 驗證 middleware
        .layer(from_fn(authenticate))
}
