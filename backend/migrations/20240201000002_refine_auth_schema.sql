-- Refine Users Table (Remove updated_at to match strict spec)
ALTER TABLE users DROP COLUMN updated_at;

-- Refine Sessions Table (Use UUID for ID)
-- First, clear sessions as ID type change is incompatible without conversion or if data exists with non-uuid text
DELETE FROM sessions; 

ALTER TABLE sessions ALTER COLUMN id TYPE UUID USING (gen_random_uuid()); -- Or explicitly provided UUID
ALTER TABLE sessions ALTER COLUMN id SET DEFAULT gen_random_uuid();
