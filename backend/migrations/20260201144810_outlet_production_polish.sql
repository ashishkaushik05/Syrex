-- Phase 10 Polish: Production-ready improvements for outlets
-- 1. Add soft delete support
-- 2. Add composite index for parent queries
-- 3. Prepare for pagination (no schema changes needed)

-- 1. Add soft delete column
ALTER TABLE outlets
ADD COLUMN deleted_at TIMESTAMPTZ DEFAULT NULL;

-- 2. Add composite index for parent + created_at queries
-- This optimizes: WHERE parent_id = ? ORDER BY created_at DESC
CREATE INDEX idx_outlets_parent_created
ON outlets(parent_id, created_at DESC)
WHERE deleted_at IS NULL;

-- 3. Add index on deleted_at for filtering active outlets
CREATE INDEX idx_outlets_deleted
ON outlets(deleted_at)
WHERE deleted_at IS NOT NULL;

-- 4. Update list queries to exclude soft-deleted outlets by default
-- (This is handled in application code, no schema change needed)
