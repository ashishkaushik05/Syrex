-- Add status enum type
CREATE TYPE organization_status AS ENUM ('active', 'inactive', 'onboarding');

-- Add manager_id and status to organizations table
ALTER TABLE organizations
    ADD COLUMN manager_id UUID REFERENCES users(id),
    ADD COLUMN status organization_status NOT NULL DEFAULT 'onboarding';

-- Create index for manager lookups (one user can manage multiple orgs?)
-- Assuming one user can manage multiple orgs for now, or at least we want to find orgs managed by a user.
CREATE INDEX idx_organizations_manager_id ON organizations(manager_id);
