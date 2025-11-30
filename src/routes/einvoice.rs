use axum::{Router, routing};
use crate::handlers::invoice_handler;

pub fn get_invoice_route() -> axum::Router {
    let get_invoice = invoice_handler::get_invoice;
    let get_invoice_header = invoice_handler::get_invoice_header;
    let get_carrier = invoice_handler::get_carrier;
    let get_carrier_header = invoice_handler::get_carrier_header;

    Router::new()
        .route("/invoice", routing::get(get_invoice))
        .route("/invoice/header", routing::get(get_invoice_header))
        .route("/carrier", routing::get(get_carrier))
        .route("/carrier/header", routing::get(get_carrier_header))
}