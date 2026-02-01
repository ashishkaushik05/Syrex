use crate::auth::errors::AuthError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IamError {
    #[error("Role not found")]
    RoleNotFound,

    #[error("Permission not found")]
    PermissionNotFound,

    #[error("User not found")]
    UserNotFound,

    #[error("Organization not found")]
    OrgNotFound,

    #[error("Role already exists")]
    RoleAlreadyExists,

    #[error("Permission already exists")]
    PermissionAlreadyExists,

    #[error("Forbidden: Missing required permission '{0}'")]
    Forbidden(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl From<IamError> for AuthError {
    fn from(err: IamError) -> Self {
        match err {
            IamError::Forbidden(_) => AuthError::Forbidden,
            // Wait, user explicitly asked "403 only NOT 401".
            // AuthError::Unauthorized is usually 401.
            // I need to update AuthError to have a Forbidden variant.
            IamError::RoleNotFound
            | IamError::PermissionNotFound
            | IamError::UserNotFound
            | IamError::OrgNotFound => AuthError::NotFound,
            IamError::RoleAlreadyExists | IamError::PermissionAlreadyExists => {
                AuthError::UserAlreadyExists
            } // Reuse conflict
            IamError::Database(e) => AuthError::DatabaseError(e),
        }
    }
}
