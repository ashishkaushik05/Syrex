-- ========================================
-- Syrex Backend Test Data Seeding Script
-- ========================================
-- This script populates the database with realistic test data for manual API testing.
-- It creates test users, organizations, outlets, products, assets, complaints, and warranties.
--
-- IMPORTANT: This script is designed to be run AFTER migrations have been applied.
-- It will DELETE existing test data before inserting new data.
--
-- Password for all test users: "password123"
-- Hash: $2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYqVr/qvQu6

-- Clean up existing test data (in reverse dependency order)
DELETE FROM inventory_ledger WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%');
DELETE FROM warranties WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%');
DELETE FROM complaints WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%');
DELETE FROM assets WHERE serial_number LIKE 'TEST-%';
DELETE FROM products WHERE name LIKE 'Test %';
DELETE FROM outlets WHERE name LIKE 'Test %';
DELETE FROM user_role_assignments WHERE user_id IN (SELECT id FROM users WHERE phone LIKE '9198765%');
DELETE FROM user_org_assignments WHERE user_id IN (SELECT id FROM users WHERE phone LIKE '9198765%');
DELETE FROM organizations WHERE name LIKE 'Test %';
DELETE FROM users WHERE phone LIKE '9198765%';

-- Seed Test Users
-- Password for all test users: "password123" (hashed with Argon2)
-- Hash: $argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc

INSERT INTO users (id, email, password_hash, name, phone, created_at) VALUES
('00000000-0000-0000-0000-000000000001', 'test.admin@example.com', '$argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc', 'Test Admin User', '919876543210', NOW()),
('00000000-0000-0000-0000-000000000002', 'test.manager@example.com', '$argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc', 'Test Manager User', '919876543211', NOW()),
('00000000-0000-0000-0000-000000000003', 'test.staff@example.com', '$argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc', 'Test Staff User', '919876543212', NOW()),
('00000000-0000-0000-0000-000000000004', 'test.unverified@example.com', '$argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc', 'Test Unverified User', '919876543213', NOW());

-- Seed Test Organizations
INSERT INTO organizations (id, name, type, created_at) VALUES
('10000000-0000-0000-0000-000000000001', 'Test Company', 'company', NOW()),
('10000000-0000-0000-0000-000000000002', 'Test Region', 'region', NOW()),
('10000000-0000-0000-0000-000000000003', 'Test Outlet', 'outlet', NOW());

-- Seed Test Outlets
INSERT INTO outlets (id, name, outlet_type, phone, org_id, address, city, state, pincode, created_at) VALUES
('20000000-0000-0000-0000-000000000001', 'Test Main Outlet', 'exclusive_store', '919876543220', '10000000-0000-0000-0000-000000000001', '123 Main Street', 'Mumbai', 'Maharashtra', '400001', NOW()),
('20000000-0000-0000-0000-000000000002', 'Test Service Center', 'dealer', '919876543221', '10000000-0000-0000-0000-000000000002', '456 Service Road', 'Pune', 'Maharashtra', '411001', NOW()),
('20000000-0000-0000-0000-000000000003', 'Test Warehouse', 'distributor', '919876543222', '10000000-0000-0000-0000-000000000001', '789 Warehouse Lane', 'Bangalore', 'Karnataka', '560001', NOW());

-- Seed Test Products
INSERT INTO products (id, name, category, brand_name, description, base_price, warranty_months, created_at) VALUES
('30000000-0000-0000-0000-000000000001', 'Test Tubular Battery', 'tall_tubular_battery', 'TestBrand', '150Ah tubular battery for testing', 12000.00, 24, NOW()),
('30000000-0000-0000-0000-000000000002', 'Test Automotive Battery', 'automotive_battery', 'TestBrand', '12V automotive battery for testing', 5000.00, 12, NOW()),
('30000000-0000-0000-0000-000000000003', 'Test Solar Battery', 'solar_battery', 'TestBrand', '200Ah solar battery for testing', 18000.00, 36, NOW()),
('30000000-0000-0000-0000-000000000004', 'Test Inverter Battery', 'inverter_battery', 'TestBrand', '150Ah inverter battery for testing', 10000.00, 24, NOW()),
('30000000-0000-0000-0000-000000000005', 'Test Lithium Battery', 'lithium_battery', 'TestBrand', '100Ah lithium battery for testing', 25000.00, 60, NOW());

-- Seed Test Assets
INSERT INTO assets (id, product_id, serial_number, status, condition, current_outlet_id, created_at) VALUES
('40000000-0000-0000-0000-000000000001', '30000000-0000-0000-0000-000000000001', 'TEST-REF-001', 'in_stock', 'new', '20000000-0000-0000-0000-000000000001', NOW()),
('40000000-0000-0000-0000-000000000002', '30000000-0000-0000-0000-000000000001', 'TEST-REF-002', 'sold', 'new', '20000000-0000-0000-0000-000000000001', NOW()),
('40000000-0000-0000-0000-000000000003', '30000000-0000-0000-0000-000000000002', 'TEST-WM-001', 'in_stock', 'new', '20000000-0000-0000-0000-000000000002', NOW()),
('40000000-0000-0000-0000-000000000004', '30000000-0000-0000-0000-000000000003', 'TEST-AC-001', 'in_transit', 'new', NULL, NOW()),
('40000000-0000-0000-0000-000000000005', '30000000-0000-0000-0000-000000000004', 'TEST-MW-001', 'sold', 'used', '20000000-0000-0000-0000-000000000003', NOW());

-- Seed Test Complaints
INSERT INTO complaints (id, asset_id, outlet_id, customer_name, customer_phone, description, request_type, status, created_at) VALUES
('50000000-0000-0000-0000-000000000001', '40000000-0000-0000-0000-000000000002', '20000000-0000-0000-0000-000000000001', 'John Doe', '919999999991', 'Refrigerator not cooling properly', 'performance', 'open', NOW()),
('50000000-0000-0000-0000-000000000002', '40000000-0000-0000-0000-000000000005', '20000000-0000-0000-0000-000000000003', 'Jane Smith', '919999999992', 'Microwave display not working', 'performance', 'investigating', NOW()),
('50000000-0000-0000-0000-000000000003', '40000000-0000-0000-0000-000000000002', '20000000-0000-0000-0000-000000000001', 'Bob Johnson', '919999999993', 'Need installation service', 'other', 'resolved', NOW()),
('50000000-0000-0000-0000-000000000004', '40000000-0000-0000-0000-000000000005', '20000000-0000-0000-0000-000000000003', 'Alice Brown', '919999999994', 'Product replacement request', 'replacement', 'open', NOW());

-- Assign roles to test users
-- Note: Roles must exist in the system (created by migrations)
INSERT INTO user_role_assignments (user_id, role_id, org_id)
SELECT '00000000-0000-0000-0000-000000000001', id, '10000000-0000-0000-0000-000000000001'
FROM roles WHERE name = 'Admin' LIMIT 1;

INSERT INTO user_role_assignments (user_id, role_id, org_id)
SELECT '00000000-0000-0000-0000-000000000002', id, '10000000-0000-0000-0000-000000000002'
FROM roles WHERE name = 'Manager' LIMIT 1;

INSERT INTO user_role_assignments (user_id, role_id, org_id)
SELECT '00000000-0000-0000-0000-000000000003', id, '10000000-0000-0000-0000-000000000003'
FROM roles WHERE name = 'Staff' LIMIT 1;

-- Assign users to organizations
INSERT INTO user_org_assignments (user_id, org_id) VALUES
('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000001'),
('00000000-0000-0000-0000-000000000002', '10000000-0000-0000-0000-000000000002'),
('00000000-0000-0000-0000-000000000003', '10000000-0000-0000-0000-000000000003');

-- Display summary
DO $$
DECLARE
    user_count INT;
    org_count INT;
    outlet_count INT;
    product_count INT;
    asset_count INT;
    complaint_count INT;
BEGIN
    SELECT COUNT(*) INTO user_count FROM users WHERE phone LIKE '9198765%';
    SELECT COUNT(*) INTO org_count FROM organizations WHERE name LIKE 'Test %';
    SELECT COUNT(*) INTO outlet_count FROM outlets WHERE name LIKE 'Test %';
    SELECT COUNT(*) INTO product_count FROM products WHERE name LIKE 'Test %';
    SELECT COUNT(*) INTO asset_count FROM assets WHERE serial_number LIKE 'TEST-%';
    SELECT COUNT(*) INTO complaint_count FROM complaints WHERE customer_phone LIKE '91999999999%';
    
    RAISE NOTICE '========================================';
    RAISE NOTICE 'Test Data Seeding Complete!';
    RAISE NOTICE '========================================';
    RAISE NOTICE 'Test Users Created: %', user_count;
    RAISE NOTICE 'Test Organizations: %', org_count;
    RAISE NOTICE 'Test Outlets: %', outlet_count;
    RAISE NOTICE 'Test Products: %', product_count;
    RAISE NOTICE 'Test Assets: %', asset_count;
    RAISE NOTICE 'Test Complaints: %', complaint_count;
    RAISE NOTICE '========================================';
    RAISE NOTICE 'Test Credentials:';
    RAISE NOTICE '   Admin:    919876543210 / password123';
    RAISE NOTICE '   Manager:  919876543211 / password123';
    RAISE NOTICE '   Staff:    919876543212 / password123';
    RAISE NOTICE '========================================';
END $$;

-- Fix to align workflow permissions with IAM system (until granular permissions are added)
UPDATE workflow_transitions SET permission_key = 'warranty:write' WHERE permission_key LIKE 'warranty.%';
