-- Production performance indexes

-- Login performance (lookup by phone)
CREATE INDEX IF NOT EXISTS idx_users_phone ON users(phone);

-- Session validation (lookup by user_id and expiration)
CREATE INDEX IF NOT EXISTS idx_sessions_user_expires ON sessions(user_id, expires_at);

-- Asset search (lookup by serial number)
CREATE INDEX IF NOT EXISTS idx_assets_serial_number ON assets(serial_number);

-- Outlet filtering for assets
CREATE INDEX IF NOT EXISTS idx_assets_current_outlet_id ON assets(current_outlet_id);

-- Complaint filtering
CREATE INDEX IF NOT EXISTS idx_complaints_asset_status ON complaints(asset_id, status);

-- Warranty filtering
CREATE INDEX IF NOT EXISTS idx_warranties_asset_outlet ON warranties(asset_id, outlet_id);
