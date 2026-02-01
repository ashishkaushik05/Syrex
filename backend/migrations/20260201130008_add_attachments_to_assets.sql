-- Add attachments column to assets table
-- This will store an array of attachment metadata as JSONB
-- Example: [{"type": "image", "url": "http://...", "filename": "battery.jpg"}]

ALTER TABLE assets
ADD COLUMN attachments JSONB DEFAULT '[]'::jsonb NOT NULL;

-- Add index for querying attachments
CREATE INDEX idx_assets_attachments ON assets USING GIN (attachments);
