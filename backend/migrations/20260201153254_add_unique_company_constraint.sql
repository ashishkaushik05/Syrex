-- Add unique constraint for single root company
-- Purpose: Prevent accidental creation of multiple company-level organizations
-- This ensures there's only one top-level company entity in the system

CREATE UNIQUE INDEX uniq_company_root
ON organizations(type)
WHERE type = 'company' AND deleted_at IS NULL;

-- This partial index ensures:
-- 1. Only one active (non-deleted) company can exist
-- 2. Deleted companies don't interfere with the constraint
-- 3. All other organization types can have multiple instances
