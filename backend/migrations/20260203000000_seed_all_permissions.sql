-- Seed all system permissions
INSERT INTO permissions (id, key, description) VALUES
(gen_random_uuid(), 'org:view', 'View organization details'),
(gen_random_uuid(), 'org:manage', 'Manage organization settings'),
(gen_random_uuid(), 'iam:view', 'View IAM roles and permissions'),
(gen_random_uuid(), 'iam:manage', 'Manage IAM roles and assignments'),
(gen_random_uuid(), 'assets:read', 'View assets'),
(gen_random_uuid(), 'assets:write', 'Create and update assets'),
(gen_random_uuid(), 'assets:delete', 'Delete assets'),
(gen_random_uuid(), 'catalog:read', 'View product catalog'),
(gen_random_uuid(), 'catalog:write', 'Manage product catalog'),
(gen_random_uuid(), 'catalog:delete', 'Delete products'),
(gen_random_uuid(), 'outlet:read', 'View outlets'),
(gen_random_uuid(), 'outlet:write', 'Manage outlets'),
(gen_random_uuid(), 'outlet:delete', 'Delete outlets'),
(gen_random_uuid(), 'complaint:read', 'View complaints'),
(gen_random_uuid(), 'complaint:write', 'Manage complaints'),
(gen_random_uuid(), 'complaint:delete', 'Delete complaints'),
(gen_random_uuid(), 'warranty:read', 'View warranties'),
(gen_random_uuid(), 'warranty:write', 'Manage warranties'),
(gen_random_uuid(), 'attachment:read', 'View attachments'),
(gen_random_uuid(), 'attachment:write', 'Upload attachments'),
(gen_random_uuid(), 'attachment:delete', 'Delete attachments'),
(gen_random_uuid(), 'audit:view', 'View audit logs'),
(gen_random_uuid(), 'users:read', 'View users'),
(gen_random_uuid(), 'users:write', 'Manage users'),
(gen_random_uuid(), 'users:delete', 'Delete users'),
(gen_random_uuid(), 'reports:view', 'View reports'),
(gen_random_uuid(), 'reports:export', 'Export reports'),
(gen_random_uuid(), 'workflow:view', 'View workflows'),
(gen_random_uuid(), 'workflow:manage', 'Manage workflow definitions'),
(gen_random_uuid(), 'workflow:execute', 'Execute workflow transitions')
ON CONFLICT (key) DO UPDATE SET description = EXCLUDED.description;

-- Assign all permissions to Admin role
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'Admin'
ON CONFLICT DO NOTHING;

-- Assign most permissions to Manager role (everything except iam:manage and users:delete)
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.name = 'Manager' 
  AND p.key NOT IN ('iam:manage', 'users:delete')
ON CONFLICT DO NOTHING;

-- Assign basic permissions to Staff role
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.name = 'Staff' 
  AND p.key IN ('complaint:read', 'complaint:write', 'assets:read', 'outlet:read', 'warranty:read')
ON CONFLICT DO NOTHING;
