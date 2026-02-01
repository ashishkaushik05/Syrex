-- 1. Enum Safety (CHECK Constraints)
-- Assets
ALTER TABLE assets ADD CONSTRAINT chk_asset_status CHECK (status IN (
    'in_stock', 'in_transit', 'sold', 'customer_possession', 'under_service', 'scrapped'
));
ALTER TABLE assets ADD CONSTRAINT chk_asset_condition CHECK (condition IN (
    'new', 'used', 'refurbished', 'damaged', 'repaired'
));
-- Inventory Ledger
ALTER TABLE inventory_ledger ADD CONSTRAINT chk_ledger_movement CHECK (movement_type IN (
    'inward', 'outward', 'transfer', 'return', 'replacement', 'adjustment'
));
-- Products
ALTER TABLE products ADD CONSTRAINT chk_product_category CHECK (category IN (
    'tubular_battery', 'automotive_battery', 'solar_battery', 'inverter_battery', 
    'lithium_battery', 'lithium_ess'
));

-- 2. Ledger Index Tweak (Composite Index for performance)
DROP INDEX IF EXISTS idx_ledger_asset_id;
CREATE INDEX idx_ledger_asset_created ON inventory_ledger(asset_id, created_at DESC);

-- 3. Product Uniqueness (Case-Insensitive)
-- This prevents duplicate product names regardless of case (Battery vs battery)
CREATE UNIQUE INDEX idx_products_name_ci ON products(LOWER(name));

-- 4. Auto-update updated_at Trigger
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Apply to products (idempotent - safe for re-runs)
DROP TRIGGER IF EXISTS trg_products_updated ON products;
CREATE TRIGGER trg_products_updated
BEFORE UPDATE ON products
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Apply to assets (idempotent - safe for re-runs)
DROP TRIGGER IF EXISTS trg_assets_updated ON assets;
CREATE TRIGGER trg_assets_updated
BEFORE UPDATE ON assets
FOR EACH ROW EXECUTE FUNCTION set_updated_at();
