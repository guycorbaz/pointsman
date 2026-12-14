//! Deletes what is past its period: the originals, the fingerprints, then the events of the
//! journal with the documents that they tell of.
//!
//! The state of a document tells first that its original expired; its file goes afterwards. So
//! a stop leaves at most files of expired documents, which the next purge deletes.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use super::Step;
use crate::routing::Desk;
use crate::store::{Error, Future, Purge, PurgeEnd, Purged, Rule, Store};

/// Why a purge did not do everything. Holds no path: it ends up in the log.
#[derive(Debug, thiserror::Error)]
enum Problem {
    #[error("a file operation failed: {}", .0.kind())]
    Io(#[from] io::Error),
    #[error(transparent)]
    Store(#[from] Error),
}

struct Run<'a> {
    store: &'a Store,
    desk: &'a Desk,
    rule: &'a Rule,
    before: &'a dyn Fn(Step) -> io::Result<()>,
    stopping: &'a AtomicBool,
    purged: Purged,
}

/// Runs the three purges, each one also when an earlier one failed.
pub fn run(
    store: &Store,
    desk: &Desk,
    rule: &Rule,
    before: &dyn Fn(Step) -> io::Result<()>,
    stopping: &AtomicBool,
) -> Purged {
    let mut run = Run {
        store,
        desk,
        rule,
        before,
        stopping,
        purged: Purged {
            removed: Vec::new(),
            end: PurgeEnd::Done,
        },
    };
    run.correct();
    let is_synced = run.originals();
    run.fingerprints();
    run.journal(is_synced);
    if run.is_stopping() {
        run.purged.end = PurgeEnd::Stopped;
    }
    run.purged
}

impl Run<'_> {
    fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
    }

    /// Keeps the purges going after a failure, which the incident tells of.
    fn failed(&mut self, purge: Purge, problem: &Problem) {
        tracing::error!(kind = purge.as_str(), %problem, "a purge failed");
        self.purged.end = PurgeEnd::Failed;
    }

    /// Nothing else reports a failure here: what is not corrected is kept.
    fn correct(&self) {
        match self.store.correct_future(self.rule) {
            Ok(found) if found == Future::default() => {}
            Ok(found) => tracing::warn!(
                documents = found.documents,
                fingerprints = found.fingerprints,
                events = found.events,
                "dated later than now: documents and fingerprints count from tonight, events \
                 stay until their date"
            ),
            Err(error) => tracing::error!(%error, "dates later than now are not corrected"),
        }
    }

    fn ended(&mut self, purge: Purge, was_due: bool, removed: u64) {
        if was_due {
            tracing::info!(kind = purge.as_str(), removed, "purge ended");
            self.purged.removed.push((purge, removed));
        }
    }

    /// Returns whether no file deleted here can come back after a power cut.
    fn originals(&mut self) -> bool {
        let purge = Purge::Originals;
        let due = match self.store.due_originals(self.rule) {
            Ok(due) => due,
            Err(error) => {
                self.failed(purge, &error.into());
                return false;
            }
        };
        let mut was_due = false;
        for id in &due {
            if self.is_stopping() {
                break;
            }
            match self.expire(id) {
                Ok(expired) => was_due |= expired,
                Err(problem) => self.failed(purge, &problem),
            }
        }
        let leftovers = match self.expired_files() {
            Ok(files) => files,
            Err(problem) => {
                self.failed(purge, &problem);
                self.ended(purge, was_due, 0);
                return false;
            }
        };
        let mut removed = 0;
        for id in &leftovers {
            if self.is_stopping() {
                break;
            }
            match self.delete(id) {
                Ok(()) => removed += 1,
                Err(problem) => self.failed(purge, &problem),
            }
        }
        let synced = if leftovers.is_empty() {
            Ok(())
        } else {
            self.sync()
        };
        if let Err(problem) = &synced {
            self.failed(purge, problem);
        }
        self.ended(purge, was_due || !leftovers.is_empty(), removed);
        synced.is_ok()
    }

    /// Returns false when the original has to be kept after all.
    fn expire(&self, document_id: &str) -> Result<bool, Problem> {
        (self.before)(Step::ExpireOriginal)?;
        // An undo, a return or another demand about the document runs: the next night.
        let Some(_reserved) = self.desk.reserve(document_id) else {
            return Ok(false);
        };
        Ok(self.store.expire_original(document_id, self.rule)?)
    }

    /// The expired documents whose file is there.
    fn expired_files(&self) -> Result<Vec<String>, Problem> {
        (self.before)(Step::ListOriginals)?;
        let expired: HashSet<String> = self.store.expired_documents()?;
        if expired.is_empty() {
            return Ok(Vec::new());
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(self.store.documents_folder())? {
            if let Ok(name) = entry?.file_name().into_string()
                && expired.contains(&name)
            {
                files.push(name);
            }
        }
        Ok(files)
    }

    fn delete(&self, document_id: &str) -> Result<(), Problem> {
        (self.before)(Step::DeleteOriginal)?;
        fs::remove_file(self.store.documents_folder().join(document_id))?;
        Ok(())
    }

    fn sync(&self) -> Result<(), Problem> {
        (self.before)(Step::SyncOriginals)?;
        File::open(self.store.documents_folder())?.sync_all()?;
        Ok(())
    }

    fn fingerprints(&mut self) {
        let purge = Purge::Fingerprints;
        let store = self.store;
        let (removed, result) = self.in_parts(Step::PurgeFingerprints, |rule| {
            store.purge_fingerprints(rule)
        });
        if let Err(problem) = &result {
            self.failed(purge, problem);
        }
        self.ended(purge, removed > 0, removed);
    }

    /// `may_forget` is false while the file of an expired document might come back: once the
    /// document is forgotten, nothing leads to it.
    fn journal(&mut self, may_forget: bool) {
        let purge = Purge::Journal;
        let mut removed = 0;
        let old = if may_forget {
            self.store.old_documents(self.rule)
        } else {
            Ok(Vec::new())
        };
        match old {
            Ok(old) => {
                for id in &old {
                    if self.is_stopping() {
                        break;
                    }
                    match self.forget(id) {
                        Ok(events) => removed += events,
                        Err(problem) => self.failed(purge, &problem),
                    }
                }
            }
            Err(error) => self.failed(purge, &error.into()),
        }
        let store = self.store;
        let (events, result) = self.in_parts(Step::PurgeEvents, |rule| store.purge_events(rule));
        if let Err(problem) = &result {
            self.failed(purge, problem);
        }
        removed += events;
        self.ended(purge, removed > 0, removed);
    }

    fn forget(&self, document_id: &str) -> Result<u64, Problem> {
        (self.before)(Step::ForgetDocument)?;
        let Some(_reserved) = self.desk.reserve(document_id) else {
            return Ok(0);
        };
        Ok(self.store.forget_document(document_id, self.rule)?)
    }

    /// Repeats a deletion until it finds nothing more. Other work on the database goes on
    /// between two parts.
    fn in_parts(
        &self,
        step: Step,
        delete: impl Fn(&Rule) -> Result<u64, Error>,
    ) -> (u64, Result<(), Problem>) {
        let mut removed = 0;
        loop {
            if self.is_stopping() {
                return (removed, Ok(()));
            }
            let part = (self.before)(step)
                .map_err(Problem::from)
                .and_then(|()| Ok(delete(self.rule)?));
            match part {
                Ok(0) => return (removed, Ok(())),
                Ok(part) => removed += part,
                Err(problem) => return (removed, Err(problem)),
            }
        }
    }
}
