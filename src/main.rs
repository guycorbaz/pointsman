mod alerts;
mod auth;
mod cli;
mod config;
mod files;
mod i18n;
mod intake;
mod jobs;
mod routing;
mod store;
mod task;
mod web;

use std::env;
use std::ffi::OsString;
use std::future::IntoFuture;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::oneshot;

use alerts::Alerts;
use intake::Intake;
use jobs::Jobs;
use routing::Executor;
use store::Store;
use task::{Bell, Task};

const PORT_VARIABLE: &str = "POINTSMAN_PORT";
const DEFAULT_PORT: u16 = 8080;
const DATA_VARIABLE: &str = "POINTSMAN_DATA";
const DEFAULT_DATA: &str = "/data";
const HEALTHCHECK_TIMEOUT: Duration = Duration::from_secs(3);
/// How long open connections, then the running tasks, may each delay a stop; `docker stop` kills after 10 s.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("pointsman: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let arguments: Vec<&str> = arguments
        .iter()
        .map(|argument| argument.to_str().unwrap_or_default())
        .collect();
    match arguments.as_slice() {
        [] => {
            let port = parse_port(env::var_os(PORT_VARIABLE))?;
            tracing_subscriber::fmt().with_ansi(false).init();
            let store = open_store(&data_folder(env::var_os(DATA_VARIABLE)))?;
            // Read now, so that an unreadable revision stops the start, not each page.
            store.active().map_err(|error| error.to_string())?;
            let store = Arc::new(store);
            // Before anything can show, take or copy a document. The documents of the
            // routings that the last stop cut short are back in their queues before a
            // restore holds what waits there.
            let (executor, bell) = Executor::new(store.clone());
            executor.recover().map_err(|error| error.to_string())?;
            store
                .hold_after_restore()
                .map_err(|error| error.to_string())?;
            // The error holds no path, as everything else that may be logged.
            let intake = Intake::new(store.clone()).map_err(|error| {
                format!(
                    "{DATA_VARIABLE} must name a folder that Pointsman can write in: {}",
                    error.kind()
                )
            })?;
            let jobs = Jobs::new(store.clone(), intake.monitor(), executor.desk())
                .map_err(|error| error.to_string())?;
            serve(port, store, intake, jobs, (executor, bell))
                .map_err(|error| format!("cannot serve on port {port}: {error}"))
        }
        ["healthcheck"] => {
            let port = parse_port(env::var_os(PORT_VARIABLE))?;
            healthcheck(port, HEALTHCHECK_TIMEOUT)
                .map_err(|error| format!("healthcheck on port {port} failed: {error}"))
        }
        ["config", "import", options @ .., "-"] if matches!(options, [] | [cli::CONFIRM_PURGE]) => {
            let store = open_store(&data_folder(env::var_os(DATA_VARIABLE)))?;
            cli::import(&store, io::stdin().lock(), !options.is_empty())
        }
        _ => Err(format!(
            "usage: pointsman [healthcheck | config import [{}] -]",
            cli::CONFIRM_PURGE
        )),
    }
}

/// An empty variable is kept, and names no folder.
fn data_folder(value: Option<OsString>) -> PathBuf {
    value.map_or_else(|| DEFAULT_DATA.into(), PathBuf::from)
}

fn open_store(folder: &Path) -> Result<Store, String> {
    Store::open(folder).map_err(|error| match error {
        store::Error::NoFolder | store::Error::Folder(_) => {
            format!("{DATA_VARIABLE} must name an existing, writable folder: {error}")
        }
        _ => error.to_string(),
    })
}

/// An unset variable means the default port; a set but unusable one is an error.
fn parse_port(value: Option<OsString>) -> Result<u16, String> {
    let Some(value) = value else {
        return Ok(DEFAULT_PORT);
    };
    value
        .to_str()
        .and_then(|text| text.parse().ok())
        .filter(|port| *port != 0)
        .ok_or_else(|| format!("{PORT_VARIABLE} must be a port from 1 to 65535, not {value:?}"))
}

#[tokio::main]
async fn serve(
    port: u16,
    store: Arc<Store>,
    intake: Intake,
    jobs: Jobs,
    (executor, bell): (Executor, Bell),
) -> io::Result<()> {
    // As PID 1 in the container, the process gets no default signal action.
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;

    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
    tracing::info!(port, version = env!("CARGO_PKG_VERSION"), "listening");
    let alerts = Alerts::new(store.clone(), intake.monitor());
    let router = web::router(store, intake.monitor(), executor.desk());
    let tasks = [
        Task::start(alerts)?,
        Task::start(intake)?,
        Task::start(jobs)?,
        Task::start(executor.watch())?,
        Task::start_with(executor, bell)?,
    ];
    let (stop, stopped) = oneshot::channel::<()>();
    let mut server = pin!(
        axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .into_future()
    );

    tokio::select! {
        result = &mut server => return result,
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
    drop(stop);
    let result = tokio::time::timeout(SHUTDOWN_GRACE, server)
        .await
        .unwrap_or(Ok(()));
    Task::stop_all(tasks, SHUTDOWN_GRACE);
    result
}

/// Succeeds only when the local `/health` answers 200 before the timeout.
fn healthcheck(port: u16, timeout: Duration) -> io::Result<()> {
    const EXPECTED: &[u8] = b"HTTP/1.1 200 ";

    let deadline = Instant::now() + timeout;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, timeout)?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;

    let mut start = [0; EXPECTED.len()];
    let mut filled = 0;
    while filled < start.len() {
        // The timeout covers the whole answer, not each read.
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(remaining))?;
        match stream.read(&mut start[filled..])? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            count => filled += count,
        }
    }
    if start == EXPECTED {
        Ok(())
    } else {
        Err(io::Error::other("the answer is not HTTP 200"))
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    #[test]
    fn port_defaults_to_8080_and_follows_the_variable() {
        assert_eq!(parse_port(None), Ok(8080));
        assert_eq!(parse_port(Some("9000".into())), Ok(9000));
    }

    #[test]
    fn unusable_port_is_refused_and_names_the_variable() {
        for value in ["0", "abc", "", "70000"] {
            let message = parse_port(Some(value.into())).unwrap_err();
            assert!(message.contains("POINTSMAN_PORT"), "{value:?}: {message}");
        }
    }

    /// Runs the healthcheck against a server that sends `answer` and stays open.
    fn healthcheck_against(answer: &'static [u8]) -> io::Result<()> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(answer).unwrap();
            let _ = wait.recv();
        });
        let result = healthcheck(port, Duration::from_millis(500));
        drop(done);
        server.join().unwrap();
        result
    }

    #[test]
    fn healthcheck_accepts_only_status_200() {
        assert!(healthcheck_against(b"HTTP/1.1 200 OK\r\n\r\n").is_ok());
        assert!(healthcheck_against(b"HTTP/1.1 503 Service Unavailable\r\n\r\n").is_err());
    }

    #[test]
    fn healthcheck_fails_on_timeout() {
        assert!(healthcheck_against(b"").is_err());
        assert!(healthcheck_against(b"HTTP/1.1").is_err());
    }

    #[test]
    fn healthcheck_fails_when_the_connection_is_refused() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        assert!(healthcheck(port, Duration::from_millis(500)).is_err());
    }
}
