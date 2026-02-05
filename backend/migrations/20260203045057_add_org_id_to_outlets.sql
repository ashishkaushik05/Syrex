-- Add org_id to outlets table to link with organizations
ALTER TABLE outlets 
ADD COLUMN org_id UUID REFERENCES organizations(id);

CREATE INDEX idx_outlets_org_id ON outlets(org_id);
