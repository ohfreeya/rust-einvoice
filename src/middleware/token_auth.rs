use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

pub async fn authenticate(req: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    // INFO:　validate jwt token
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok());

    match token {
        Some("Bearer mysecrettoken") => Ok(next.run(req).await),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}
