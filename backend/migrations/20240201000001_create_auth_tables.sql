-- Create Users Table (Identity Only)
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    phone TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create Sessions Table (Server-side)
CREATE TABLE sessions (
    id TEXT PRIMARY KEY, -- Random Token
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for phone lookups
CREATE INDEX idx_users_phone ON users(phone);
-- Index for session lookups (primary key is already indexed, but explicit good habit if queries vary)
-- But PK is enough for simple KV lookup.
