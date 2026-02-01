-- Phase 10: Outlet/Distributor Management
-- Create outlets table and link to assets

-- 1. Create outlets table
CREATE TABLE outlets (
    id UUID PRIMARY KEY,
    
    -- Core identity
    name TEXT NOT NULL,
    outlet_type TEXT NOT NULL CHECK (outlet_type IN ('distributor', 'dealer', 'exclusive_store')),
    
    -- Contact information
    phone TEXT NOT NULL,
    email TEXT,
    
    -- Address
    address TEXT,
    city TEXT,
    state TEXT,
    pincode TEXT,
    
    -- Business documents
    pan_number TEXT,
    gst_number TEXT,
    aadhar_number TEXT,
    
    -- Brand
    brand_name TEXT,
    
    -- Sales contact
    sales_person_name TEXT,
    sales_person_number TEXT,
    
    -- Banking details
    account_holder_name TEXT,
    bank_name TEXT,
    bank_branch_name TEXT,
    bank_account_number TEXT,
    ifsc_code TEXT,
    account_type TEXT,
    
    -- Hierarchy
    parent_id UUID REFERENCES outlets(id),
    
    -- Timestamps
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- 2. Indexes and constraints
CREATE INDEX idx_outlets_parent ON outlets(parent_id);

-- Unique GST (only for non-NULL values)
CREATE UNIQUE INDEX idx_outlets_gst ON outlets(gst_number)
WHERE gst_number IS NOT NULL;

-- 3. Auto-update updated_at trigger
-- Create the function if it doesn't exist
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_outlets_updated ON outlets;
CREATE TRIGGER trg_outlets_updated
    BEFORE UPDATE ON outlets
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();
