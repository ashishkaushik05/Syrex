use actix_web::web;
pub mod health;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/health").route(web::get().to(health::health_check)));

    cfg.service(
        web::scope("/auth")
            .wrap(crate::auth::middleware::AuthMiddleware)
            .route("/users", web::post().to(crate::auth::handlers::register))
            .route("/login", web::post().to(crate::auth::handlers::login))
            .route("/logout", web::post().to(crate::auth::handlers::logout))
            .route("/me", web::get().to(crate::auth::handlers::get_me))
            .route("/me", web::patch().to(crate::auth::handlers::update_me)),
    );
}
