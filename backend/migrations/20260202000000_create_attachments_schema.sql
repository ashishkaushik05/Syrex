-- Phase 18: Create Attachments Schema
-- Generic attachment system for storing file metadata
-- Files are stored in MinIO, only metadata in PostgreSQL

CREATE TABLE attachments (
    id UUID PRIMARY KEY,
    
    -- Generic entity reference (domain-agnostic)
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    
    -- MinIO object reference
    file_key TEXT NOT NULL UNIQUE,
    
    -- File metadata
    file_name TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_size BIGINT NOT NULL,
    
    -- Audit
    uploaded_by UUID REFERENCES users(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for listing attachments by entity
CREATE INDEX idx_attach_entity ON attachments(entity_type, entity_id);

-- Index for audit queries
CREATE INDEX idx_attach_user ON attachments(uploaded_by);

-- Index for file key lookups
CREATE INDEX idx_attach_file_key ON attachments(file_key);
