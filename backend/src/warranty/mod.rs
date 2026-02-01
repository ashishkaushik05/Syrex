pub mod api;
pub mod errors;
pub mod models;
pub mod repo;
pub mod service;
#[cfg(test)]
mod tests;

pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {
    api::configure(cfg);
}
