-- Revoke UPDATE and DELETE permissions on audit_logs from PUBLIC
-- This ensures that only the table owner (superuser) can modify logs,
-- preventing standard application users from tampering with audit history.
REVOKE UPDATE, DELETE ON audit_logs FROM PUBLIC;
