use rusqlite::{Connection, TransactionBehavior};

use super::Error;

/// The files of `migrations/`, in order: the n-th one brings the database to version n.
/// A released file never changes.
const MIGRATIONS: &[&str] = &[
    include_str!("../../migrations/0001_config_and_journal.sql"),
    include_str!("../../migrations/0002_documents_and_claims.sql"),
    include_str!("../../migrations/0003_routings_steps_copies.sql"),
    include_str!("../../migrations/0004_undos_incidents.sql"),
];

pub fn run(connection: &mut Connection) -> Result<(), Error> {
    let supported = MIGRATIONS.len() as i64;
    for (version, migration) in (1..).zip(MIGRATIONS) {
        // Immediate: a second process starting now waits, then sees the new version.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let found: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if found > supported {
            return Err(Error::NewerDatabase { found, supported });
        }
        if found < version {
            transaction.execute_batch(migration)?;
            transaction.pragma_update(None, "user_version", version)?;
        }
        transaction.commit()?;
    }
    Ok(())
}
