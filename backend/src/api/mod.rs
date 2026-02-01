use actix_web::web;

pub mod auth;
pub mod health;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/health").route(web::get().to(health::health_check)));

    cfg.service(
        web::scope("/auth")
            .wrap(crate::auth::middleware::AuthMiddleware)
            .route("/users", web::post().to(auth::register))
            .route("/login", web::post().to(auth::login))
            .route("/logout", web::post().to(auth::logout))
            .route("/me", web::get().to(crate::auth::handlers::get_me))
            .route("/me", web::patch().to(crate::auth::handlers::update_me)),
    );
}
