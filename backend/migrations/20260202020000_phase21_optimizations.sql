-- Phase 21 Optimizations

-- 1. Soft Delete for Products
ALTER TABLE products ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;

-- 2. Indexes for Users
CREATE INDEX IF NOT EXISTS idx_users_created_at ON users(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_users_phone ON users(phone);
CREATE INDEX IF NOT EXISTS idx_users_name ON users(name);

-- 3. Indexes for Products
CREATE INDEX IF NOT EXISTS idx_products_category ON products(category);
CREATE INDEX IF NOT EXISTS idx_products_created_at ON products(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_products_name ON products(name);
CREATE INDEX IF NOT EXISTS idx_products_brand_name ON products(brand_name);

-- 4. Indexes for Audit Logs
CREATE INDEX IF NOT EXISTS idx_audit_log_org_created ON audit_logs(org_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_log_user_created ON audit_logs(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_log_entity ON audit_logs(entity_type, entity_id, created_at DESC);

-- 5. Indexes for Workflow History
CREATE INDEX IF NOT EXISTS idx_workflow_history_instance_created ON workflow_instance_history(workflow_instance_id, created_at DESC);

-- 6. Indexes for Workflow Instances
CREATE INDEX IF NOT EXISTS idx_workflow_instances_created ON workflow_instances(created_at DESC);
