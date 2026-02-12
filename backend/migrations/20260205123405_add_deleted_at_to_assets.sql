-- Add deleted_at column to assets table for soft delete
ALTER TABLE assets ADD COLUMN deleted_at TIMESTAMPTZ;

-- Create index for filtering deleted assets
CREATE INDEX idx_assets_deleted_at ON assets(deleted_at);
