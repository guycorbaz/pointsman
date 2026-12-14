use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

/// Makes the ids of every record: UUIDv7, strictly increasing, so that the order
/// of the ids is the order of the events.
#[derive(Default)]
pub struct IdGenerator {
    last: u128,
}

impl IdGenerator {
    /// Must run inside a write transaction: another process may have written ids,
    /// and the clock may have gone back since.
    pub fn next(&mut self, connection: &Connection) -> rusqlite::Result<String> {
        let stored: Option<String> = connection
            .query_row(
                "SELECT MAX(id) FROM (SELECT MAX(id) AS id FROM journal_events
                 UNION ALL SELECT MAX(id) FROM config_revisions)",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        let stored = stored
            .and_then(|id| Uuid::try_parse(&id).ok())
            .map_or(0, |id| id.as_u128());
        self.last = after(self.last.max(stored), candidate());
        Ok(Uuid::from_u128(self.last).to_string())
    }
}

#[cfg(not(test))]
fn candidate() -> Uuid {
    Uuid::now_v7()
}

#[cfg(test)]
use super::tests::candidate;

/// `candidate`, or the id that follows `last` when the candidate does not.
fn after(last: u128, candidate: Uuid) -> u128 {
    // The low 62 bits are random: adding one leaves the version and variant alone.
    candidate.as_u128().max(last + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_follows_the_last_one_even_when_the_clock_goes_back() {
        let last = Uuid::parse_str("ffffffff-0000-7000-8000-000000000001").unwrap();
        let next = Uuid::from_u128(after(last.as_u128(), Uuid::now_v7()));
        assert_eq!(next.to_string(), "ffffffff-0000-7000-8000-000000000002");
        assert_eq!(next.get_version_num(), 7);

        let candidate = Uuid::now_v7();
        assert_eq!(after(1, candidate), candidate.as_u128());
    }
}
