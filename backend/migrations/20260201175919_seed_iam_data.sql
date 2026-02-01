-- Seed Initial Permissions
INSERT INTO permissions (id, key, description) VALUES
    (gen_random_uuid(), 'iam.manage', 'Manage IAM roles and permissions'),
    (gen_random_uuid(), 'org.manage', 'Manage organization structure'),
    (gen_random_uuid(), 'product.manage', 'Manage product catalog'),
    (gen_random_uuid(), 'asset.manage', 'Manage assets and inventory'),
    (gen_random_uuid(), 'complaint.manage', 'View and create complaints'),
    (gen_random_uuid(), 'complaint.assign', 'Assign complaints to engineers'),
    (gen_random_uuid(), 'complaint.resolve', 'Resolve and close complaints')
ON CONFLICT (key) DO NOTHING;

-- Seed Initial Roles
INSERT INTO roles (id, name) VALUES
    (gen_random_uuid(), 'Admin'),
    (gen_random_uuid(), 'Manager'),
    (gen_random_uuid(), 'Staff')
ON CONFLICT (name) DO NOTHING;

-- Map Permissions to Roles
-- Admin gets everything
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.name = 'Admin' AND p.key IN (
    'iam.manage', 'org.manage', 'product.manage', 'asset.manage', 
    'complaint.manage', 'complaint.assign', 'complaint.resolve'
);

-- Manager gets everything except iam.manage
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.name = 'Manager' AND p.key IN (
    'org.manage', 'product.manage', 'asset.manage', 
    'complaint.manage', 'complaint.assign', 'complaint.resolve'
);

-- Staff gets basic complaint access
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.name = 'Staff' AND p.key IN (
    'complaint.manage'
);
