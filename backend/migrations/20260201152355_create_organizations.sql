-- Create organizations table
-- Purpose: Define business hierarchy structure (regions, outlets, service heads, etc.)
-- This is pure structural modeling - no permissions or authorization logic

CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL, -- OrganizationType enum
    parent_id UUID REFERENCES organizations(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);

-- Performance indexes
CREATE INDEX idx_org_parent ON organizations(parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX idx_org_type ON organizations(type);
CREATE INDEX idx_org_active ON organizations(deleted_at) WHERE deleted_at IS NULL;

-- Auto-update updated_at trigger
CREATE TRIGGER set_organizations_updated_at
    BEFORE UPDATE ON organizations
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();

-- Create user_org_assignments table
-- Purpose: Link users to organization nodes
-- Many-to-many relationship

CREATE TABLE user_org_assignments (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    
    PRIMARY KEY (user_id, org_id)
);

-- Performance indexes
CREATE INDEX idx_user_org_user ON user_org_assignments(user_id);
CREATE INDEX idx_user_org_org ON user_org_assignments(org_id);
