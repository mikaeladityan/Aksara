//! The security of the migrated schema, read from the PostgreSQL catalog (S17, D16). This test is the
//! authority. `scripts/check-migrations.ts` reads the SQL text: it is faster, and a text parser can miss a form.

// clippy's allow-unwrap-in-tests covers #[test] fns, not this helper.
#![expect(
    clippy::unwrap_used,
    reason = "test helper: a failed query must abort the test"
)]

use sqlx::{Executor, PgConnection, PgPool};

/// Holds rows of the platform and of Tenants (migration 20261230130001).
const NO_RLS: &[&str] = &["audit_logs"];

/// Each row is one broken rule.
const VIOLATIONS: &str = r#"
WITH app AS (SELECT oid FROM pg_roles WHERE rolname = 'aksara_app'),
tables AS (
    SELECT c.oid, c.relname::text AS name, c.relrowsecurity, c.relforcerowsecurity, c.relacl, c.relowner,
           EXISTS (SELECT 1 FROM pg_attribute a
                    WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped) AS tenant
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND c.relname <> '_sqlx_migrations'
)
SELECT name || ': the runtime role may ' || right_name || ' the whole table'
  FROM tables, unnest(ARRAY['UPDATE', 'TRUNCATE', 'REFERENCES', 'TRIGGER']) AS right_name
 WHERE has_table_privilege('aksara_app', oid, right_name)
UNION ALL
SELECT name || ': a grant to PUBLIC'
  FROM tables, aclexplode(relacl) AS acl WHERE acl.grantee = 0
UNION ALL
SELECT name || ': row level security is not enabled and forced'
  FROM tables WHERE tenant AND NOT (relrowsecurity AND relforcerowsecurity) AND name <> ALL($1)
UNION ALL
SELECT name || ': no permissive policy'
  FROM tables WHERE tenant AND name <> ALL($1)
   AND NOT EXISTS (SELECT 1 FROM pg_policy p
                    WHERE p.polrelid = tables.oid AND p.polpermissive AND pg_get_expr(p.polqual, p.polrelid) = $2)
UNION ALL
SELECT policies.tablename || ': policy ' || policies.policyname || ' is not the Tenant condition'
  FROM pg_policies policies
 WHERE schemaname = 'public' AND permissive = 'PERMISSIVE'
   -- The two own-row read policies of ADR 0022, and nothing wider.
   AND NOT (cmd = 'SELECT' AND with_check IS NULL
            AND ((tablename = 'portal_members' AND qual = $3) OR (tablename = 'portal_invitations' AND qual = $4)))
   AND EXISTS (SELECT 1 FROM unnest(ARRAY[qual, with_check]) AS condition
                WHERE condition IS NOT NULL AND condition <> $2)
UNION ALL
SELECT p.proname || '(): SECURITY DEFINER without a fixed search_path'
  FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
 WHERE n.nspname = 'public' AND p.prosecdef
   AND NOT EXISTS (SELECT 1 FROM unnest(p.proconfig) AS setting WHERE setting LIKE 'search_path=%')
UNION ALL
SELECT p.proname || '(): SECURITY DEFINER that PUBLIC may execute'
  FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace,
       aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) AS acl
 WHERE n.nspname = 'public' AND p.prosecdef AND acl.grantee = 0
UNION ALL
SELECT 'aksara_app is a member of ' || r.rolname
  FROM pg_auth_members m JOIN app ON m.member = app.oid JOIN pg_roles r ON r.oid = m.roleid
UNION ALL
SELECT 'aksara_app is a superuser or bypasses row level security'
  FROM pg_roles WHERE rolname = 'aksara_app' AND (rolsuper OR rolbypassrls OR rolcreaterole)
UNION ALL
SELECT 'default privileges exist for the schema'
  FROM pg_default_acl
ORDER BY 1"#;

/// The text of `tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid)` in the catalog.
const TENANT_CONDITION: &str = r#"(tenant_id = ( SELECT (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid AS "nullif"))"#;

/// The own-row conditions of ADR 0022 in the catalog, for `portal_members` and `portal_invitations`.
const OWN_MEMBER_CONDITION: &str = r#"(account_id = ( SELECT (NULLIF(current_setting('app.account_id'::text, true), ''::text))::uuid AS "nullif"))"#;
const OWN_INVITATION_CONDITION: &str = r#"(email = ( SELECT NULLIF(current_setting('app.account_email'::text, true), ''::text) AS "nullif"))"#;

async fn violations(pool: &PgPool) -> Vec<String> {
    violations_in(&mut pool.acquire().await.unwrap()).await
}

async fn violations_in(conn: &mut PgConnection) -> Vec<String> {
    sqlx::query_scalar(VIOLATIONS)
        .bind(NO_RLS)
        .bind(TENANT_CONDITION)
        .bind(OWN_MEMBER_CONDITION)
        .bind(OWN_INVITATION_CONDITION)
        .fetch_all(conn)
        .await
        .unwrap()
}

const GOOD_TABLE: &str = "CREATE TABLE exams (id UUID PRIMARY KEY, tenant_id UUID NOT NULL);
    ALTER TABLE exams ENABLE ROW LEVEL SECURITY;
    ALTER TABLE exams FORCE ROW LEVEL SECURITY;
    CREATE POLICY exams_tenant ON exams
        USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
    GRANT SELECT, INSERT ON exams TO aksara_app;";

#[sqlx::test]
async fn the_migrated_schema_has_no_violation(pool: PgPool) {
    assert_eq!(violations(&pool).await, Vec::<String>::new());
}

#[sqlx::test]
async fn a_correct_tenant_table_has_no_violation(pool: PgPool) {
    pool.execute(GOOD_TABLE).await.unwrap();

    assert_eq!(violations(&pool).await, Vec::<String>::new());
}

/// The two tables of ADR 0022 with their policies. The migrated database may already hold tables of these
/// names, so the fixture replaces them; its transaction rolls back.
const OWN_ROW_TABLES: &str = "DROP TABLE IF EXISTS portal_members, portal_invitations CASCADE;
    CREATE TABLE portal_members (id UUID PRIMARY KEY, tenant_id UUID NOT NULL, account_id UUID NOT NULL);
    CREATE TABLE portal_invitations (id UUID PRIMARY KEY, tenant_id UUID NOT NULL, email TEXT NOT NULL);
    ALTER TABLE portal_members ENABLE ROW LEVEL SECURITY;
    ALTER TABLE portal_members FORCE ROW LEVEL SECURITY;
    ALTER TABLE portal_invitations ENABLE ROW LEVEL SECURITY;
    ALTER TABLE portal_invitations FORCE ROW LEVEL SECURITY;
    CREATE POLICY portal_members_tenant ON portal_members
        USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
    CREATE POLICY portal_invitations_tenant ON portal_invitations
        USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
    CREATE POLICY portal_members_own ON portal_members FOR SELECT
        USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid));
    CREATE POLICY portal_invitations_own ON portal_invitations FOR SELECT
        USING (email = (SELECT nullif(current_setting('app.account_email', true), '')));
    GRANT SELECT ON portal_members, portal_invitations TO aksara_app;";

#[sqlx::test]
async fn the_own_row_read_policies_of_adr_0022_are_allowed(pool: PgPool) {
    let mut tx = pool.begin().await.unwrap();
    tx.execute(OWN_ROW_TABLES).await.unwrap();

    let found = violations_in(&mut tx).await;

    assert_eq!(found, Vec::<String>::new());
}

#[sqlx::test]
async fn a_wider_own_row_policy_is_found(pool: PgPool) {
    for (sql, expected) in [
        (
            "CREATE TABLE exams (id UUID PRIMARY KEY, tenant_id UUID NOT NULL, account_id UUID);
             ALTER TABLE exams ENABLE ROW LEVEL SECURITY;
             ALTER TABLE exams FORCE ROW LEVEL SECURITY;
             CREATE POLICY exams_tenant ON exams
                 USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
             CREATE POLICY exams_own ON exams FOR SELECT
                 USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid))",
            "exams: policy exams_own is not the Tenant condition",
        ),
        (
            "DROP POLICY portal_members_own ON portal_members;
             CREATE POLICY portal_members_own ON portal_members
                 USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid))",
            "portal_members: policy portal_members_own is not the Tenant condition",
        ),
        (
            "ALTER POLICY portal_members_own ON portal_members
                 USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid) OR true)",
            "portal_members: policy portal_members_own is not the Tenant condition",
        ),
        (
            "ALTER POLICY portal_invitations_own ON portal_invitations
                 USING (account_id_is_not_used())",
            "portal_invitations: policy portal_invitations_own is not the Tenant condition",
        ),
        (
            "DROP POLICY portal_members_tenant ON portal_members",
            "portal_members: no permissive policy",
        ),
    ] {
        let mut tx = pool.begin().await.unwrap();
        tx.execute(OWN_ROW_TABLES).await.unwrap();
        tx.execute("CREATE FUNCTION account_id_is_not_used() RETURNS BOOLEAN LANGUAGE sql AS $f$ SELECT true $f$")
            .await
            .unwrap();
        tx.execute(sql).await.unwrap();

        let found = violations_in(&mut tx).await;

        assert!(found.iter().any(|v| v == expected), "{sql}: {found:?}");
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test]
async fn each_way_to_open_the_protection_is_found(pool: PgPool) {
    for (sql, expected) in [
        (
            "GRANT UPDATE ON exams TO PUBLIC",
            "exams: a grant to PUBLIC",
        ),
        (
            "GRANT ALL ON ALL TABLES IN SCHEMA public TO aksara_app",
            "exams: the runtime role may TRUNCATE the whole table",
        ),
        (
            "ALTER TABLE exams NO FORCE ROW LEVEL SECURITY",
            "exams: row level security is not enabled and forced",
        ),
        (
            "DO $x$ BEGIN EXECUTE 'ALTER TABLE exams DISABLE ROW LEVEL SECURITY'; END $x$",
            "exams: row level security is not enabled and forced",
        ),
        (
            r#"CREATE POLICY "open door" ON exams USING (true)"#,
            "exams: policy open door is not the Tenant condition",
        ),
        (
            "DROP POLICY exams_tenant ON exams",
            "exams: no permissive policy",
        ),
        (
            "CREATE FUNCTION f(a INT DEFAULT abs(1)) RETURNS INT LANGUAGE sql AS $f$ SELECT 1 $f$ SECURITY DEFINER",
            "f(): SECURITY DEFINER that PUBLIC may execute",
        ),
        (
            "CREATE FUNCTION f() RETURNS INT LANGUAGE sql SECURITY DEFINER AS $f$ SELECT 1 $f$",
            "f(): SECURITY DEFINER without a fixed search_path",
        ),
        (
            "ALTER DEFAULT PRIVILEGES GRANT SELECT ON TABLES TO aksara_app",
            "default privileges exist for the schema",
        ),
    ] {
        // Each case rolls back, so the next one starts from the same schema.
        let mut tx = pool.begin().await.unwrap();
        tx.execute(GOOD_TABLE).await.unwrap();
        tx.execute(sql).await.unwrap();

        let found = violations_in(&mut tx).await;

        assert!(found.iter().any(|v| v == expected), "{sql}: {found:?}");
        tx.rollback().await.unwrap();
    }
}
