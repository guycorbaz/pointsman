//! Background work: a thread that looks about once a second for something to do, and
//! stops cleanly with the process.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use std::{io, thread};

/// How long a task waits between two looks.
const TICK: Duration = Duration::from_secs(1);

pub trait Work: Send + 'static {
    /// Names the thread, and the task in the log.
    const NAME: &'static str;

    /// Does what is due.
    fn tick(&mut self);

    /// Drops what a panic in `tick` may have left half done.
    fn reset(&mut self);

    /// Set when the process stops: the work must end as soon as it can.
    fn stopping(&self) -> &Arc<AtomicBool>;
}

/// What wakes a task before its next look, and what the task listens to.
pub type Bell = (Sender<()>, Receiver<()>);

/// A running task.
pub struct Task {
    stopping: Arc<AtomicBool>,
    stop: Sender<()>,
    ended: Receiver<()>,
}

impl Task {
    /// Runs the work on its own thread until `stop_all` stops it.
    pub fn start<W: Work>(work: W) -> io::Result<Self> {
        Self::start_with(work, mpsc::channel())
    }

    /// Runs the work as `start` does, and looks again each time the bell rings.
    pub fn start_with<W: Work>(work: W, (stop, woken): Bell) -> io::Result<Self> {
        let stopping = work.stopping().clone();
        let (end, ended) = mpsc::channel();
        thread::Builder::new()
            .name(W::NAME.to_owned())
            .spawn(move || {
                // Dropped last, after the work, which tells the other end.
                let _end: Sender<()> = end;
                let mut work = work;
                loop {
                    if catch_unwind(AssertUnwindSafe(|| work.tick())).is_err() {
                        tracing::error!(task = W::NAME, "a task panicked and starts again");
                        work.reset();
                    }
                    // One look serves everything that rang until now.
                    let first = woken.recv_timeout(TICK);
                    while woken.try_recv().is_ok() {}
                    let is_stopping = work.stopping().load(Ordering::Relaxed);
                    if is_stopping || first == Err(RecvTimeoutError::Disconnected) {
                        return;
                    }
                }
            })?;
        Ok(Self {
            stopping,
            stop,
            ended,
        })
    }

    /// Asks the tasks to stop, and gives them this long together to finish what they
    /// do. The end of the process may cut them short at any point without loss.
    pub fn stop_all(tasks: impl IntoIterator<Item = Self>, grace: Duration) {
        let deadline = Instant::now() + grace;
        let ended: Vec<_> = tasks
            .into_iter()
            .map(|task| {
                task.stopping.store(true, Ordering::Relaxed);
                let _ = task.stop.send(());
                task.ended
            })
            .collect();
        for ended in ended {
            let _ = ended.recv_timeout(deadline.saturating_duration_since(Instant::now()));
        }
    }
}
