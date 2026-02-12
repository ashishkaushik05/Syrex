-- Clean up old permission keys and replace with new standardized keys
DELETE FROM role_permissions;
DELETE FROM permissions WHERE key LIKE '%.%';

-- This allows the next migration (20260203000000_seed_all_permissions.sql) to properly seed
