use super::errors::ComplaintError;
use super::models::{AssignEngineerRequest, Complaint, CreateComplaintRequest};
use super::repo;
use crate::audit;
use crate::business::metadata::{
    AssetId, AssetStatus, AuditEntityType, ComplaintId, ComplaintStatus, OutletId, UserId,
};
use crate::inventory::repo as inventory_repo;
use sqlx::PgPool;
use uuid::Uuid;

/// Purpose: Create a new complaint
/// Inputs: pool, request
/// Output: Created complaint
/// Errors: InvalidData, AssetNotFound, AssetScrapped, Database
pub async fn create_complaint(
    pool: &PgPool,
    req: CreateComplaintRequest,
) -> Result<Complaint, ComplaintError> {
    // Validation
    if req.customer_name.trim().is_empty() {
        return Err(ComplaintError::InvalidData(
            "Customer name cannot be empty".to_string(),
        ));
    }

    if req.customer_phone.trim().is_empty() {
        return Err(ComplaintError::InvalidData(
            "Customer phone cannot be empty".to_string(),
        ));
    }

    if req.description.trim().is_empty() {
        return Err(ComplaintError::InvalidData(
            "Description cannot be empty".to_string(),
        ));
    }

    // Verify asset exists and is not scrapped
    let asset = inventory_repo::get_asset_by_id(pool, req.asset_id)
        .await?
        .ok_or(ComplaintError::AssetNotFound)?;

    if asset.status == AssetStatus::Scrapped {
        return Err(ComplaintError::AssetScrapped);
    }

    // Create complaint with initial status = Open
    let id = ComplaintId(Uuid::new_v4());
    Ok(repo::create_complaint(pool, id, req).await?)
}

/// Purpose: Get complaint by ID
/// Inputs: pool, id
/// Output: Optional complaint
/// Errors: Database
pub async fn get_complaint(
    pool: &PgPool,
    id: ComplaintId,
) -> Result<Option<Complaint>, ComplaintError> {
    Ok(repo::get_complaint(pool, id).await?)
}

/// Purpose: List complaints with filters
/// Inputs: pool, filters
/// Output: List of complaints
/// Errors: Database
pub async fn list_complaints(
    pool: &PgPool,
    asset_id: Option<AssetId>,
    outlet_id: Option<OutletId>,
    status: Option<ComplaintStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
    search: Option<String>,
) -> Result<(Vec<Complaint>, i64), ComplaintError> {
    Ok(repo::list_complaints(pool, asset_id, outlet_id, status, limit, offset, search).await?)
}

/// Purpose: Assign engineer to complaint
/// Inputs: pool, id, request
/// Output: Updated complaint
/// Errors: NotFound, InvalidTransition, Database
/// Business Rules:
/// - Only Open or Investigating complaints can be assigned
/// - Transitions to Assigned status
pub async fn assign_engineer(
    pool: &PgPool,
    id: ComplaintId,
    req: AssignEngineerRequest,
) -> Result<Complaint, ComplaintError> {
    // Get current complaint
    let complaint = repo::get_complaint(pool, id)
        .await?
        .ok_or(ComplaintError::NotFound)?;

    // Validate state transition
    match complaint.status {
        ComplaintStatus::Open | ComplaintStatus::Investigating => {
            // Valid states for assignment
        }
        _ => {
            return Err(ComplaintError::InvalidTransition(format!(
                "Cannot assign engineer from status: {:?}",
                complaint.status
            )));
        }
    }

    // Update to Assigned status
    Ok(repo::assign_engineer(pool, id, req, ComplaintStatus::Assigned).await?)
}

/// Purpose: Resolve complaint
/// Inputs: pool, id, operator_id
/// Output: Updated complaint
/// Errors: NotFound, InvalidTransition, Database
/// Business Rules:
/// - Only Assigned or Investigating complaints can be resolved
/// - Transitions to Resolved status
/// - Audits the action
pub async fn resolve_complaint(
    pool: &PgPool,
    id: ComplaintId,
    operator_id: Option<UserId>,
) -> Result<Complaint, ComplaintError> {
    // Get current complaint
    let complaint = repo::get_complaint(pool, id)
        .await?
        .ok_or(ComplaintError::NotFound)?;

    // Validate state transition
    match complaint.status {
        ComplaintStatus::Assigned | ComplaintStatus::Investigating => {
            // Valid states for resolution
        }
        _ => {
            return Err(ComplaintError::InvalidTransition(format!(
                "Cannot resolve from status: {:?}",
                complaint.status
            )));
        }
    }

    // Keep old state for audit
    let old_complaint = complaint.clone();

    // Update to Resolved status
    let new_complaint = repo::update_status(pool, id, ComplaintStatus::Resolved).await?;

    // Audit
    if let Err(e) = audit::record(
        pool,
        operator_id,
        new_complaint
            .outlet_id
            .map(|id| crate::business::metadata::OrganizationId(id.0)), // OutletId is OrganizationId essentially? No, distinct types.
        // Wait. OutletId and OrganizationId are different newtypes.
        // Audit log expects OrganizationId.
        // Is Outlet an Organization? Yes, OrganizationType::Outlet.
        // So OutletId(Uuid) corresponds to OrganizationId(Uuid).
        // I need to cast it.
        // But `outlet_id` in `new_complaint` is `Option<OutletId>`.
        // metadata.rs: `pub struct OutletId(pub Uuid);`
        // metadata.rs: `pub struct OrganizationId(pub Uuid);`
        // So `id.0` gives Uuid. Wrap in `OrganizationId`.
        AuditEntityType::Complaint,
        new_complaint.id.0,
        "resolved",
        Some(&old_complaint),
        Some(&new_complaint),
    )
    .await
    {
        return Err(ComplaintError::Database(e));
    }

    Ok(new_complaint)
}

/// Purpose: Reject complaint
/// Inputs: pool, id
/// Output: Updated complaint
/// Errors: NotFound, InvalidTransition, Database
/// Business Rules:
/// - Only Open complaints can be rejected
/// - Transitions to Rejected status
pub async fn reject_complaint(pool: &PgPool, id: ComplaintId) -> Result<Complaint, ComplaintError> {
    // Get current complaint
    let complaint = repo::get_complaint(pool, id)
        .await?
        .ok_or(ComplaintError::NotFound)?;

    // Validate state transition
    match complaint.status {
        ComplaintStatus::Open => {
            // Valid state for rejection
        }
        _ => {
            return Err(ComplaintError::InvalidTransition(format!(
                "Cannot reject from status: {:?}",
                complaint.status
            )));
        }
    }

    // Update to Rejected status
    Ok(repo::update_status(pool, id, ComplaintStatus::Rejected).await?)
}

/// Purpose: Close complaint
/// Inputs: pool, id
/// Output: Updated complaint
/// Errors: NotFound, InvalidTransition, Database
/// Business Rules:
/// - Only Resolved complaints can be closed
/// - Transitions to Closed status (final state)
pub async fn close_complaint(pool: &PgPool, id: ComplaintId) -> Result<Complaint, ComplaintError> {
    // Get current complaint
    let complaint = repo::get_complaint(pool, id)
        .await?
        .ok_or(ComplaintError::NotFound)?;

    // Validate state transition
    match complaint.status {
        ComplaintStatus::Resolved => {
            // Valid state for closure
        }
        _ => {
            return Err(ComplaintError::InvalidTransition(format!(
                "Cannot close from status: {:?}",
                complaint.status
            )));
        }
    }

    // Update to Closed status
    Ok(repo::update_status(pool, id, ComplaintStatus::Closed).await?)
}

/// Purpose: Update complaint details
/// Inputs: pool, id, request
/// Output: Updated complaint
/// Errors: NotFound, Database
pub async fn update_complaint(
    pool: &PgPool,
    id: ComplaintId,
    req: super::models::UpdateComplaintRequest,
) -> Result<Complaint, ComplaintError> {
    // Check existence
    if repo::get_complaint(pool, id).await?.is_none() {
        return Err(ComplaintError::NotFound);
    }

    Ok(repo::update_complaint(pool, id, req).await?)
}
