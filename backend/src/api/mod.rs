use actix_web::web;
pub mod health;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/health")
            .route("", web::get().to(health::health_check))
            .route("/live", web::get().to(health::live))
            .route("/ready", web::get().to(health::ready)),
    );

    cfg.service(
        web::scope("/api/v1/auth")
            .route("/users", web::post().to(crate::auth::handlers::register))
            .route("/login", web::post().to(crate::auth::handlers::login))
            .route("/logout", web::post().to(crate::auth::handlers::logout))
            .route(
                "/refresh",
                web::post().to(crate::auth::handlers::refresh_session),
            )
            .service(
                web::scope("")
                    .wrap(crate::auth::middleware::AuthMiddleware)
                    .route(
                        "/sessions",
                        web::get().to(crate::auth::handlers::list_sessions),
                    )
                    .route(
                        "/sessions/{id}",
                        web::delete().to(crate::auth::handlers::revoke_session),
                    )
                    .route("/me", web::get().to(crate::auth::handlers::get_me))
                    .route("/me", web::patch().to(crate::auth::handlers::update_me))
                    // User management endpoints (admin)
                    .route("/users", web::get().to(crate::auth::handlers::list_users))
                    .route(
                        "/users/{id}",
                        web::get().to(crate::auth::handlers::get_user_by_id),
                    )
                    .route(
                        "/users/{id}",
                        web::patch().to(crate::auth::handlers::update_user_admin),
                    )
                    .route(
                        "/users/{id}",
                        web::delete().to(crate::auth::handlers::delete_user),
                    )
                    .route(
                        "/users/batch-assign",
                        web::post().to(crate::auth::handlers::batch_assign),
                    ),
            ),
    );

    cfg.service(
        web::scope("/api/v1")
            .wrap(crate::auth::middleware::AuthMiddleware)
            .configure(crate::catalog::api::configure)
            .configure(crate::inventory::api::configure)
            .configure(crate::outlet::api::configure)
            .configure(crate::complaint::api::configure)
            .configure(crate::org::api::configure)
            .configure(crate::iam::api::configure)
            .configure(crate::audit::api::configure)
            .configure(crate::workflow::api::configure)
            .configure(crate::warranty::api::configure)
            .configure(crate::attachment::api::configure)
            .configure(crate::reporting::api::configure)
            .configure(crate::analytics::api::configure)
            .route("/health", web::get().to(crate::api::health::health_check)),
    );
}
