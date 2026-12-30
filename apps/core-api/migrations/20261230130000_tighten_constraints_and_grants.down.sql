DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        GRANT UPDATE ON admin_sessions TO aksara_app;
    END IF;
END
$$;
ALTER TABLE idempotency_keys RENAME CONSTRAINT idempotency_keys_response_ck TO idempotency_keys_check;
ALTER TABLE idempotency_keys RENAME CONSTRAINT idempotency_keys_request_hash_ck TO idempotency_keys_request_hash_check;
ALTER TABLE outbox_jobs DROP CONSTRAINT outbox_jobs_last_error_ck;
ALTER TABLE outbox_jobs DROP CONSTRAINT outbox_jobs_queue_ck;
ALTER TABLE audit_logs DROP CONSTRAINT audit_logs_action_ck;
