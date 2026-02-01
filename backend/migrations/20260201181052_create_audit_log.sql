CREATE TABLE audit_logs (
    id UUID PRIMARY KEY,

    user_id UUID REFERENCES users(id),
    org_id UUID REFERENCES organizations(id),

    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,

    action TEXT NOT NULL,          -- create/update/delete/assign/resolve/etc

    old_data JSONB,
    new_data JSONB,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- performance indexes
CREATE INDEX idx_audit_entity ON audit_logs(entity_type, entity_id);
CREATE INDEX idx_audit_user ON audit_logs(user_id);
CREATE INDEX idx_audit_org ON audit_logs(org_id);
CREATE INDEX idx_audit_time ON audit_logs(created_at DESC);
