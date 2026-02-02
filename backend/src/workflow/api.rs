use super::errors::WorkflowError;
use super::models::*;
use super::service;
use crate::auth::models::Identity;
use crate::business::metadata::{UserId, WorkflowDefinitionId, WorkflowInstanceId};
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
    req: web::Json<CreateDefinitionRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let def = service::create_definition(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(def))
}

pub async fn add_state(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
    req: web::Json<AddStateRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let state = service::add_state(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Created().json(state))
}

pub async fn add_transition(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowDefinitionId>,
    req: web::Json<AddTransitionRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let t = service::add_transition(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Created().json(t))
}

pub async fn create_instance(
    pool: web::Data<PgPool>,
    req: web::Json<CreateInstanceRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let inst = service::create_instance(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(inst))
}

pub async fn transition_instance(
    pool: web::Data<PgPool>,
    id: web::Path<WorkflowInstanceId>,
    req_body: web::Json<TransitionInstanceRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, WorkflowError> {
    let identity = req.extensions().get::<Identity>().cloned();
    let actor = identity.map(|i| UserId(i.user_id));
    let inst = service::transition(&pool, id.into_inner(), req_body.into_inner(), actor).await?;
    Ok(HttpResponse::Ok().json(inst))
}

pub async fn list_definitions(
    pool: web::Data<PgPool>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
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
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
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
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, WorkflowError> {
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
    cfg.service(
        web::scope("/workflow")
            .route("/definitions", web::post().to(create_definition))
            .route("/definitions", web::get().to(list_definitions))
            .route("/definitions/{id}", web::get().to(get_definition))
            .route("/definitions/{id}", web::delete().to(delete_definition))
            .route("/definitions/{id}/states", web::post().to(add_state))
            .route("/definitions/{id}/states", web::get().to(list_states))
            .route(
                "/definitions/{id}/transitions",
                web::post().to(add_transition),
            )
            .route(
                "/definitions/{id}/transitions",
                web::get().to(list_transitions),
            )
            .route("/instances", web::post().to(create_instance))
            .route("/instances", web::get().to(list_instances))
            .route(
                "/instances/{id}/transition",
                web::post().to(transition_instance),
            )
            .route("/instances/{id}", web::get().to(get_instance))
            .route("/instances/{id}/history", web::get().to(list_history)),
    );
}
