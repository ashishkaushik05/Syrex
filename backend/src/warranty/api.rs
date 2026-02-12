use super::errors::WarrantyError;
use super::models::{CreateWarrantyRequest, TransitionWarrantyRequest};
use super::service;
use crate::auth::models::Identity;
use crate::business::metadata::{UserId, WarrantyId};
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, web};
use sqlx::PgPool;

pub async fn create(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateWarrantyRequest>,
) -> Result<HttpResponse, WarrantyError> {
    let warranty = service::create_warranty(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(warranty))
}

pub async fn list(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<super::models::ListWarrantiesQuery>,
) -> Result<HttpResponse, WarrantyError> {
    let query = query.into_inner();
    let limit = query.limit.unwrap_or(20);
    let offset = query.offset.unwrap_or(0);
    let (data, total) = service::list_warranties(
        &pool,
        limit,
        offset,
        query.outlet_id,
        query.asset_id,
        query.search,
    )
    .await?;

    let response = crate::common::models::PaginatedResponse {
        data,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
) -> Result<HttpResponse, WarrantyError> {
    let warranty = service::get_warranty(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(warranty))
}

pub async fn transition(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req_body: ValidatedJson<TransitionWarrantyRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, WarrantyError> {
    let identity = req.extensions().get::<std::sync::Arc<Identity>>().cloned();
    let actor = identity.map(|i| UserId(i.user_id));

    let warranty =
        service::transition(&pool, id.into_inner(), req_body.into_inner(), actor).await?;

    Ok(HttpResponse::Ok().json(warranty))
}

pub async fn update_test_report(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req: ValidatedJson<super::models::UpdateTestReportRequest>,
) -> Result<HttpResponse, WarrantyError> {
    let warranty = service::update_test_report(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Ok().json(warranty))
}

pub async fn execute_replacement(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req_body: ValidatedJson<super::models::ExecuteReplacementRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, WarrantyError> {
    let identity = req.extensions().get::<std::sync::Arc<Identity>>().cloned();
    let actor = identity.map(|i| UserId(i.user_id));

    let response =
        service::execute_replacement(&pool, id.into_inner(), req_body.into_inner(), actor).await?;

    Ok(HttpResponse::Ok().json(response))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/warranties")
            // Consolidating root resource
            .service(
                web::resource("")
                    .route(
                        web::get()
                            .to(list)
                            .wrap(PermissionGuard::new(PermissionKey::WarrantyRead)),
                    )
                    .route(
                        web::post()
                            .to(create)
                            .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
                    ),
            )
            .service(
                web::resource("/{id}").route(
                    web::get()
                        .to(get)
                        .wrap(PermissionGuard::new(PermissionKey::WarrantyRead)),
                ),
            )
            .service(
                web::resource("/{id}/transition")
                    .route(web::post().to(transition))
                    .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
            )
            .service(
                web::resource("/{id}/test-report")
                    .route(web::put().to(update_test_report))
                    .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
            )
            .service(
                web::resource("/{id}/replacement")
                    .route(web::post().to(execute_replacement))
                    .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
            ),
    );
}
