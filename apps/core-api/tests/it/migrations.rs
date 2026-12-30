//! The migrations as a whole: a bad release is rolled back with the `down` files.

use core_api::migrations::MIGRATOR;
use sqlx::PgPool;

#[sqlx::test(migrations = false)]
async fn every_migration_reverts_and_applies_again(pool: PgPool) {
    MIGRATOR.run(&pool).await.unwrap();

    MIGRATOR.undo(&pool, 0).await.unwrap();

    let left: Vec<String> = sqlx::query_scalar(
        "SELECT relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'public' AND relkind = 'r' AND relname <> '_sqlx_migrations'
         UNION ALL
         SELECT typname::text FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace
          WHERE n.nspname = 'public' AND typtype = 'e'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(left.is_empty(), "left after the revert: {left:?}");
    MIGRATOR.run(&pool).await.unwrap();
}
