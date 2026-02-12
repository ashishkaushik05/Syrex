use super::errors::WorkflowError;
use super::models::*;
use super::service;
use crate::auth::models::Identity;
use crate::business::metadata::{UserId, WorkflowDefinitionId, WorkflowInstanceId};
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, ResponseError, web};
use sqlx::PgPool;

impl ResponseError for WorkflowError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            WorkflowError::InvalidTransition(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WorkflowError::DefinitionNotFound
            | WorkflowError::StateNotFound
            | WorkflowError::InstanceNotFound => actix_web::http::StatusCode::NOT_FOUND,
            WorkflowError::Unauthorized(_) => actix_web::http::StatusCode::UNAUTHORIZED,
            WorkflowError::Forbidden(_) => actix_web::http::StatusCode::FORBIDDEN,
            _ => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

pub async fn create_definition(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateDefinitionRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let def = service::create_definition(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(def))
}

pub async fn add_state(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
    req: ValidatedJson<AddStateRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let state = service::add_state(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Created().json(state))
}

pub async fn add_transition(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
    req: ValidatedJson<AddTransitionRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let t = service::add_transition(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Created().json(t))
}

pub async fn create_instance(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateInstanceRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let inst = service::create_instance(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(inst))
}

pub async fn transition_instance(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowInstanceId>,
    req_body: ValidatedJson<TransitionInstanceRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, WorkflowError> {
    let identity = req.extensions().get::<std::sync::Arc<Identity>>().cloned();
    let actor = identity.map(|i| UserId(i.user_id));
    let inst = service::transition(&pool, id.into_inner(), req_body.into_inner(), actor).await?;
    Ok(HttpResponse::Ok().json(inst))
}

pub async fn list_definitions(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
    let query = query.into_inner();
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (defs, total) = service::list_definitions(&pool, Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: defs,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_definition(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
) -> Result<HttpResponse, WorkflowError> {
    let def = service::get_definition(&pool, id.into_inner()).await?;
    match def {
        Some(d) => Ok(HttpResponse::Ok().json(d)),
        None => Err(WorkflowError::DefinitionNotFound),
    }
}

pub async fn delete_definition(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
) -> Result<HttpResponse, WorkflowError> {
    service::delete_definition(&pool, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}

pub async fn list_states(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
) -> Result<HttpResponse, WorkflowError> {
    let states = service::list_states(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(states))
}

pub async fn list_transitions(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
) -> Result<HttpResponse, WorkflowError> {
    let transitions = service::list_transitions(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(transitions))
}

pub async fn list_instances(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
    let query = query.into_inner();
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (instances, total) = service::list_instances(&pool, Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: instances,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_instance(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowInstanceId>,
) -> Result<HttpResponse, WorkflowError> {
    let inst = service::get_instance(&pool, id.into_inner()).await?;
    match inst {
        Some(i) => Ok(HttpResponse::Ok().json(i)),
        None => Err(WorkflowError::InstanceNotFound),
    }
}

pub async fn list_history(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowInstanceId>,
    query: ValidatedQuery<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
    let query = query.into_inner();
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (history, total) =
        service::list_history(&pool, id.into_inner(), Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: history,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/workflow")
            // Definition Management - Require WorkflowManage
            .service(
                web::resource("/definitions")
                    .route(web::post().to(create_definition))
                    .route(web::get().to(list_definitions))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowManage)),
            )
            .service(
                web::resource("/definitions/{id}")
                    .route(web::get().to(get_definition))
                    .route(web::delete().to(delete_definition))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowManage)),
            )
            .service(
                web::resource("/definitions/{id}/states")
                    .route(web::post().to(add_state))
                    .route(web::get().to(list_states))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowManage)),
            )
            .service(
                web::resource("/definitions/{id}/transitions")
                    .route(web::post().to(add_transition))
                    .route(web::get().to(list_transitions))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowManage)),
            )
            // Instance Management - Require WorkflowExecute
            .service(
                web::resource("/instances")
                    .route(web::post().to(create_instance))
                    .route(web::get().to(list_instances))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowExecute)),
            )
            .service(
                web::resource("/instances/{id}")
                    .route(web::get().to(get_instance))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowExecute)),
            )
            .service(
                web::resource("/instances/{id}/transition")
                    .route(web::post().to(transition_instance))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowExecute)),
            )
            .service(
                web::resource("/instances/{id}/history")
                    .route(web::get().to(list_history))
                    .wrap(PermissionGuard::new(PermissionKey::WorkflowExecute)),
            ),
    );
}
