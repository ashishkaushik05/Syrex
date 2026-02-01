-- Create Warranties Table
CREATE TABLE warranties (
    id UUID PRIMARY KEY,
    asset_id UUID NOT NULL REFERENCES assets(id),
    complaint_id UUID REFERENCES complaints(id),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    
    -- Workflow Link (One-to-One ownership)
    workflow_instance_id UUID NOT NULL REFERENCES workflow_instances(id) UNIQUE,

    customer_name TEXT NOT NULL,
    customer_phone TEXT NOT NULL,

    purchase_date DATE NOT NULL,
    warranty_expiry DATE NOT NULL,

    test_report JSONB,
    notes TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_warranties_asset_id ON warranties(asset_id);
CREATE UNIQUE INDEX idx_warranties_active ON warranties(asset_id) WHERE workflow_instance_id IS NOT NULL; 

-- Workflow Seeding (Default Warranty Workflow)
DO $$
DECLARE
    def_id UUID := gen_random_uuid();
    s_created UUID := gen_random_uuid();
    s_inspection UUID := gen_random_uuid();
    s_approved UUID := gen_random_uuid();
    s_rejected UUID := gen_random_uuid();
    s_replacement UUID := gen_random_uuid();
    s_completed UUID := gen_random_uuid();
    s_cancelled UUID := gen_random_uuid();
BEGIN
    -- 1. Definition
    -- Check if exists first to avoid conflict if re-run (though ID is random, key/version is unique)
    IF NOT EXISTS (SELECT 1 FROM workflow_definitions WHERE key = 'warranty_claim' AND version = 1) THEN
        INSERT INTO workflow_definitions (id, key, version)
        VALUES (def_id, 'warranty_claim', 1);

        -- 2. States
        INSERT INTO workflow_states (id, workflow_definition_id, key, is_terminal) VALUES
        (s_created, def_id, 'created', false),
        (s_inspection, def_id, 'inspection', false),
        (s_approved, def_id, 'approved', false),
        (s_rejected, def_id, 'rejected', false),
        (s_replacement, def_id, 'replacement', false),
        (s_completed, def_id, 'completed', true),
        (s_cancelled, def_id, 'cancelled', true);

        -- 3. Transitions
        INSERT INTO workflow_transitions (id, workflow_definition_id, from_state_id, to_state_id, action_key, permission_key) VALUES
        (gen_random_uuid(), def_id, s_created, s_inspection, 'start_inspection', 'warranty.inspect'),
        (gen_random_uuid(), def_id, s_inspection, s_approved, 'approve', 'warranty.approve'),
        (gen_random_uuid(), def_id, s_inspection, s_rejected, 'reject', 'warranty.reject'),
        (gen_random_uuid(), def_id, s_approved, s_replacement, 'replace', 'warranty.replace'),
        (gen_random_uuid(), def_id, s_replacement, s_completed, 'complete', 'warranty.complete'),
        
        -- Cancellation
        (gen_random_uuid(), def_id, s_created, s_cancelled, 'cancel', 'warranty.cancel'),
        (gen_random_uuid(), def_id, s_inspection, s_cancelled, 'cancel', 'warranty.cancel'),
        (gen_random_uuid(), def_id, s_approved, s_cancelled, 'cancel', 'warranty.cancel'),
        (gen_random_uuid(), def_id, s_replacement, s_cancelled, 'cancel', 'warranty.cancel');
    END IF;

END $$;
