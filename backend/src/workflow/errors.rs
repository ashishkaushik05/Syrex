use thiserror::Error;

#[derive(Error, Debug)]
pub enum WorkflowError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Workflow definition not found")]
    DefinitionNotFound,

    #[error("Workflow state not found")]
    StateNotFound,

    #[error("Workflow instance not found")]
    InstanceNotFound,

    #[error("Invalid transition: Action '{0}' not allowed from current state")]
    InvalidTransition(String),

    #[error("Workflow logic error: {0}")]
    Logic(String),

    #[error("Action requires permission '{0}'")]
    Forbidden(String),

    #[error("Authentication required: {0}")]
    Unauthorized(String),

    #[error("IAM Error: {0}")]
    Iam(#[from] crate::iam::errors::IamError),
}
