SET LOCAL lock_timeout = '5s';

-- The old release does not know the new mail kind. Its slots are short-lived counters.
DELETE FROM portal_mail_requests WHERE kind = 'invitation';
ALTER TABLE portal_mail_requests DROP CONSTRAINT portal_mail_requests_kind_ck;
ALTER TABLE portal_mail_requests ADD CONSTRAINT portal_mail_requests_kind_ck
    CHECK (kind IN ('registration', 'password_reset'));

ALTER TABLE portal_accounts DROP COLUMN last_tenant_id;
ALTER TABLE portal_sessions DROP COLUMN active_tenant_id;

DROP TABLE portal_invitation_sends;
DROP TABLE portal_invitations;
DROP TABLE portal_members;
DROP FUNCTION portal_members_keep_owner();
DROP TABLE tenants;
