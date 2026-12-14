//! What lasts too long: the copies that nobody took within the delay of their
//! destination, and the routing that does not end.

use jiff::{SignedDuration, Timestamp};
use rusqlite::{Transaction, params};

use super::documents::is_sent;
use super::ids::IdGenerator;
use super::incidents::{self, IncidentKind, Subject};
use super::routings::{COPY, COPY_COLUMNS, CopyState, Delivered, change, revision_id};
use super::{Database, Error, Store, now, stored_time, write};
use crate::auth::Actor;
use crate::config::{Config, Destination};

/// A copy that its destination should have taken by now.
#[derive(Clone, Debug)]
pub struct LateCopy {
    pub copy: Delivered,
    pub document_id: String,
    pub fingerprint: String,
    /// In bytes.
    pub size: u64,
    /// Whether its incident is open.
    pub is_open: bool,
    published_at: String,
}

/// The tables and the rows of the copies that may be reported. One of a document that is
/// being routed, or that Pointsman is deleting, waits; one that a person answered for is
/// not looked at again.
const WATCHED: &str = concat!(
    "copies JOIN documents ON documents.id = copies.document_id
         JOIN steps ON steps.id = copies.step_id
     WHERE copies.state = 'present' AND (documents.state IN ('queued', 'held') OR ",
    is_sent!("documents"),
    ")
       AND steps.state <> 'removing'
       AND NOT EXISTS (SELECT 1 FROM incidents WHERE incidents.copy_id = copies.id
           AND incidents.kind = 'copy_not_taken' AND answer IS NOT NULL)"
);

impl Store {
    /// The copies that are still recorded as present after the delay of their destination, in
    /// whatever folder chosen there, the oldest first.
    pub fn late_copies(&self, config: &Config) -> Result<Vec<LateCopy>, Error> {
        let now = Timestamp::now();
        let mut late = Vec::new();
        for destination in &config.destinations {
            let Some(limit) = limit(destination, now) else {
                continue;
            };
            let database = self.database();
            let mut statement = database.connection.prepare_cached(&format!(
                "SELECT {COPY}, copies.document_id, fingerprint, size, published_at,
                     EXISTS (SELECT 1 FROM incidents WHERE incidents.copy_id = copies.id
                         AND incidents.kind = 'copy_not_taken' AND closed_at IS NULL)
                 FROM {WATCHED} AND copies.destination_id = ?1
                   AND coalesce(copies.base_path, copies.destination_path) = ?2
                   AND published_at <= ?3"
            ))?;
            let copies =
                statement.query_map(params![destination.id, destination.path, limit], |row| {
                    Ok(LateCopy {
                        copy: Delivered::read(row)?,
                        document_id: row.get(COPY_COLUMNS)?,
                        fingerprint: row.get(COPY_COLUMNS + 1)?,
                        size: row.get::<_, i64>(COPY_COLUMNS + 2)?.unsigned_abs(),
                        published_at: row.get(COPY_COLUMNS + 3)?,
                        is_open: row.get(COPY_COLUMNS + 4)?,
                    })
                })?;
            for copy in copies {
                late.push(copy?);
            }
        }
        late.sort_by(|one, other| {
            let place = |late: &LateCopy| (late.published_at.clone(), late.copy.id.clone());
            place(one).cmp(&place(other))
        });
        Ok(late)
    }

    /// Records what a look at a late copy found: an incident when it is still `Present`,
    /// its new state otherwise. Returns false, and changes nothing, when the copy changed or
    /// another revision became active since the look began.
    pub fn record_late_copy(
        &self,
        late: &LateCopy,
        found: CopyState,
        revision: i64,
    ) -> Result<bool, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let is_watched: bool = transaction.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM {WATCHED} AND copies.id = ?1)"),
            [&late.copy.id],
            |row| row.get(0),
        )?;
        if !is_watched || revision_id(&transaction, revision)?.is_none() {
            return Ok(false);
        }
        let (at, actor) = (now(), Actor::watch());
        if found == CopyState::Present {
            let subject = Subject {
                document_id: Some(&late.document_id),
                routing_id: Some(&late.copy.routing_id),
                copy: Some(&late.copy),
            };
            let kind = IncidentKind::CopyNotTaken;
            incidents::open(&transaction, ids, &at, &actor, kind, &subject)?;
        } else {
            change(&transaction, ids, &at, &late.copy, found, &actor, false)?;
        }
        transaction.commit()?;
        Ok(true)
    }

    /// Opens the incident of a routing that takes too long. Returns false when it ended
    /// meanwhile, or did not begin.
    pub fn report_overdue(&self, routing_id: &str) -> Result<bool, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let document_id: Option<String> = transaction
            .prepare_cached("SELECT document_id FROM routings WHERE id = ?1 AND state = 'running'")?
            .query_map([routing_id], |row| row.get(0))?
            .next()
            .transpose()?;
        let Some(document_id) = document_id else {
            return Ok(false);
        };
        let subject = Subject {
            document_id: Some(&document_id),
            routing_id: Some(routing_id),
            copy: None,
        };
        let (at, kind) = (now(), IncidentKind::RoutingOverdue);
        incidents::open(&transaction, ids, &at, &Actor::watch(), kind, &subject)?;
        transaction.commit()?;
        Ok(true)
    }
}

/// Closes the incidents of the copies that a new configuration gives more time, or no
/// delay any more.
pub(super) fn follow_config(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    config: &Config,
) -> rusqlite::Result<()> {
    let now = Timestamp::now();
    let open: Vec<(String, String, String, String)> = transaction
        .prepare_cached(
            "SELECT incidents.id, copies.destination_id,
                 coalesce(base_path, destination_path), published_at
             FROM incidents JOIN copies ON copies.id = copy_id
             WHERE kind = 'copy_not_taken' AND closed_at IS NULL ORDER BY incidents.id",
        )?
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<Result<_, _>>()?;
    for (id, destination_id, folder, published_at) in open {
        let is_late = config.destinations.iter().any(|destination| {
            destination.id == destination_id
                && destination.path == folder
                && limit(destination, now).is_some_and(|limit| published_at <= limit)
        });
        if !is_late {
            incidents::close(transaction, ids, at, actor, ("id", &id), None)?;
        }
    }
    Ok(())
}

/// The stored time until which a copy had to be delivered to be late now; `None` where no
/// copy is expected to be taken.
fn limit(destination: &Destination, now: Timestamp) -> Option<String> {
    let delay = SignedDuration::from_mins(destination.taken_within()?);
    Some(stored_time(now - delay))
}
