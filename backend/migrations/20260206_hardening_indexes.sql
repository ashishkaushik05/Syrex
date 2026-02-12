-- Hardening Indexes for Phase 26

-- Audit Log performance (lookup by entity)
DO $$
BEGIN
    IF EXISTS (SELECT FROM information_schema.tables WHERE table_name = 'audit_logs') THEN
        CREATE INDEX IF NOT EXISTS idx_audit_logs_entity ON audit_logs(entity_type, entity_id);
    END IF;
END $$;

-- Workflow Instance performance (lookup by entity)
DO $$
BEGIN
    IF EXISTS (SELECT FROM information_schema.tables WHERE table_name = 'workflow_instances') THEN
        CREATE INDEX IF NOT EXISTS idx_workflow_instances_entity ON workflow_instances(entity_type, entity_id);
    END IF;
END $$;

-- Batch lookup optimization
DO $$
BEGIN
    IF EXISTS (SELECT FROM information_schema.tables WHERE table_name = 'inventory_ledger') THEN
        CREATE INDEX IF NOT EXISTS idx_inventory_ledger_asset_id ON inventory_ledger(asset_id);
    END IF;
END $$;
