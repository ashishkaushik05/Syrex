-- Drop the restrictive constraint first
ALTER TABLE products DROP CONSTRAINT IF EXISTS chk_product_category;

-- Fix invalid data
UPDATE products SET category = 'tall_tubular_battery' WHERE category = 'tubular_battery';

-- Re-add constraint with all valid enum values from Rust ProductCategory
ALTER TABLE products ADD CONSTRAINT chk_product_category CHECK (category IN (
    'automotive_battery',
    'e_rickshaw_battery',
    'inverter_battery',
    'solar_battery',
    'tall_tubular_battery',
    'charger',
    'lithium_battery',
    'lithium_ess'
));
