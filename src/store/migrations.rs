use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};

use super::Error;

/// The files of `migrations/`, in order: the n-th one brings the database to version n.
/// A released file never changes.
pub(super) const MIGRATIONS: &[&str] = &[
    include_str!("../../migrations/0001_config_and_journal.sql"),
    include_str!("../../migrations/0002_documents_and_claims.sql"),
    include_str!("../../migrations/0003_routings_steps_copies.sql"),
    include_str!("../../migrations/0004_undos_incidents.sql"),
    include_str!("../../migrations/0005_discards.sql"),
    include_str!("../../migrations/0006_incidents_without_document.sql"),
    include_str!("../../migrations/0007_fingerprints.sql"),
    include_str!("../../migrations/0008_moves.sql"),
    include_str!("../../migrations/0009_chosen_folders.sql"),
    include_str!("../../migrations/0010_mail.sql"),
    include_str!("../../migrations/0011_arrivals.sql"),
    include_str!("../../migrations/0012_digests.sql"),
];

/// Brings the database up to date. Foreign keys must be off: a migration that builds a
/// table again drops the old one, and each is checked as a whole instead.
pub fn run(connection: &mut Connection) -> Result<(), Error> {
    run_all(connection, MIGRATIONS)
}

pub(super) fn run_all(connection: &mut Connection, migrations: &[&str]) -> Result<(), Error> {
    let supported = migrations.len() as i64;
    for (version, migration) in (1..).zip(migrations) {
        // Immediate: a second process starting now waits, then sees the new version.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let found: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if found > supported {
            return Err(Error::NewerDatabase { found, supported });
        }
        if found < version {
            // Without its commit, the transaction leaves the database as it was.
            apply(transaction, migration, version).map_err(|cause| Error::Migration {
                version,
                cause: Box::new(cause),
            })?;
        }
    }
    Ok(())
}

fn apply(transaction: Transaction, migration: &str, version: i64) -> Result<(), Error> {
    transaction.execute_batch(migration)?;
    let broken = transaction
        .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
        .optional()?;
    if broken.is_some() {
        return Err(Error::BrokenReference);
    }
    transaction.pragma_update(None, "user_version", version)?;
    transaction.commit()?;
    Ok(())
}
