use super::errors::WorkflowError;
use super::models::*;
use super::service;
use crate::business::metadata::{WorkflowDefinitionId, WorkflowInstanceId};
use actix_web::{HttpResponse, ResponseError, web};
use sqlx::PgPool;

impl ResponseError for WorkflowError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            WorkflowError::InvalidTransition(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WorkflowError::DefinitionNotFound
            | WorkflowError::StateNotFound
            | WorkflowError::InstanceNotFound => actix_web::http::StatusCode::NOT_FOUND,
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
    req: web::Json<TransitionInstanceRequest>,
) -> Result<HttpResponse, WorkflowError> {
    let inst = service::transition(&pool, id.into_inner(), req.into_inner()).await?;
    Ok(HttpResponse::Ok().json(inst))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/workflow")
            .route("/definitions", web::post().to(create_definition))
            .route("/definitions/{id}/states", web::post().to(add_state))
            .route(
                "/definitions/{id}/transitions",
                web::post().to(add_transition),
            )
            .route("/instances", web::post().to(create_instance))
            .route(
                "/instances/{id}/transition",
                web::post().to(transition_instance),
            ),
    );
}
