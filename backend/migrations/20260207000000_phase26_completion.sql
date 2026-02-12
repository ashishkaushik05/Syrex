-- Phase 26 Completion: Production Hardening Indexes

-- Audit Log Indexes
CREATE INDEX IF NOT EXISTS idx_audit_logs_entity ON audit_logs(entity_type, entity_id);
CREATE INDEX IF NOT EXISTS idx_audit_logs_org ON audit_logs(org_id);
CREATE INDEX IF NOT EXISTS idx_audit_logs_user ON audit_logs(user_id);

-- Workflow Indexes
CREATE INDEX IF NOT EXISTS idx_wf_inst_def_state ON workflow_instances(workflow_definition_id, current_state_id);
CREATE INDEX IF NOT EXISTS idx_wf_hist_inst_id ON workflow_instance_history(workflow_instance_id);

-- Analytics/Reporting Support
CREATE INDEX IF NOT EXISTS idx_inventory_ledger_movement_org ON inventory_ledger(movement_type, from_outlet_id);
