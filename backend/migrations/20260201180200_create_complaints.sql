-- Create complaints table
-- Purpose: Track customer complaints about assets (batteries)
-- Lifecycle: Open → Investigating → Assigned → Resolved → Closed
-- Rejection path: Open → Rejected

CREATE TABLE complaints (
    id UUID PRIMARY KEY,
    
    -- Asset reference (required)
    asset_id UUID NOT NULL REFERENCES assets(id),
    
    -- Outlet reference (optional - may be direct customer)
    outlet_id UUID REFERENCES outlets(id),
    
    -- Customer information snapshot (immutable - do NOT join users)
    -- This preserves customer data even if user records change
    customer_name TEXT NOT NULL,
    customer_phone TEXT NOT NULL,
    alternate_phone TEXT,
    address TEXT,
    city TEXT,
    state TEXT,
    pincode TEXT,
    
    -- Complaint details
    description TEXT NOT NULL,
    request_type TEXT NOT NULL, -- ComplaintRequestType enum
    
    -- Assignment tracking
    assigned_asi UUID, -- Area Service Incharge
    assigned_engineer UUID, -- Service Engineer
    
    -- Lifecycle status
    status TEXT NOT NULL, -- ComplaintStatus enum
    
    -- Timestamps
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Performance indexes
CREATE INDEX idx_complaints_asset_id ON complaints(asset_id);
CREATE INDEX idx_complaints_outlet_id ON complaints(outlet_id) WHERE outlet_id IS NOT NULL;
CREATE INDEX idx_complaints_status ON complaints(status);
CREATE INDEX idx_complaints_created_at ON complaints(created_at DESC);
CREATE INDEX idx_complaints_assigned_engineer ON complaints(assigned_engineer) WHERE assigned_engineer IS NOT NULL;

-- Composite index for common query: "show all complaints for this asset, newest first"
CREATE INDEX idx_complaints_asset_created ON complaints(asset_id, created_at DESC);

-- Auto-update updated_at trigger
CREATE TRIGGER set_complaints_updated_at
    BEFORE UPDATE ON complaints
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();
