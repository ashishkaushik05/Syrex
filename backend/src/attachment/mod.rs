pub mod api;
pub mod errors;
pub mod models;
pub mod repo;
pub mod service;

pub use models::*;

pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {
    api::configure(cfg);
}
