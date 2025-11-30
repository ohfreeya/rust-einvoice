use axum::extract::{Query};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct InvoiceQuery {
    pub id: Option<u32>,
}

pub async fn get_invoice(Query(params): Query<InvoiceQuery>) -> String {
    match params.id {
        Some(id) => format!("Invoice with id: {}", id),
        None => "Invoice without id".to_string(),
    }
}

pub async fn get_invoice_header()-> String {
    "Invoice header".to_string()
}

pub async fn get_carrier() -> String {
    "Carrier".to_string()
}

pub async fn get_carrier_header() -> String {
    "Carrier header".to_string()
}