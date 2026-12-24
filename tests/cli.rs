//! Runs the built binary: what only a real process can show.

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const DATA: &str = "POINTSMAN_DATA";

/// Without data folder: a test that needs one gives its own.
fn pointsman(port: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pointsman"));
    command.env("POINTSMAN_PORT", port).env(DATA, "");
    command
}

struct Outcome {
    success: bool,
    stdout: String,
    stderr: String,
}

/// Runs `pointsman config import -` on `file`.
fn import(data: &Path, file: &[u8]) -> Outcome {
    import_with(data, file, &[])
}

/// Does the same with options.
fn import_with(data: &Path, file: &[u8], options: &[&str]) -> Outcome {
    let mut command = pointsman("8080")
        .env(DATA, data)
        .args(["config", "import"])
        .args(options)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = command.stdin.take().unwrap();
    // A refused file may be left partly unread.
    let _ = stdin.write_all(file);
    drop(stdin);
    let output = command.wait_with_output().unwrap();
    Outcome {
        success: output.status.success(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn page(port: u16, uri: &str) -> String {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    write!(
        stream,
        "GET {uri} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

#[test]
fn unusable_port_stops_the_start_and_names_the_variable() {
    for port in ["0", "abc", "", "70000"] {
        let output = pointsman(port).output().unwrap();
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{port:?}");
        assert!(message.contains("POINTSMAN_PORT"), "{port:?}: {message}");
    }
}

#[test]
fn serves_on_the_port_until_sigterm() {
    let free = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);

    let data = tempfile::tempdir().unwrap();
    let mut server = pointsman(&port.to_string())
        .env(DATA, data.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let healthy = wait_until(|| {
        pointsman(&port.to_string())
            .arg("healthcheck")
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    });

    // The running server shows what the command imports.
    let empty = healthy.then(|| page(port, "/"));
    let imported = import(data.path(), b"schema = 1");
    let configured = healthy.then(|| page(port, "/config"));

    // A browser keeps unused connections open; they must not block the stop.
    let idle = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
    let signalled = Command::new("kill")
        .args(["-TERM", &server.id().to_string()])
        .status();
    let stopped = wait_until(|| server.try_wait().unwrap().is_some());
    let _ = server.kill();

    assert!(healthy, "no healthy answer on port {port}");
    assert!(idle.is_ok() && signalled.unwrap().success());
    assert!(stopped, "still running after SIGTERM");
    assert!(server.wait().unwrap().success());

    assert!(empty.unwrap().starts_with("HTTP/1.1 303 "));
    assert!(imported.success, "{}", imported.stderr);
    let configured = configured.unwrap();
    assert!(configured.contains("Active revision 1"), "{configured}");
    assert!(configured.contains("by cli"), "{configured}");

    let mut log = String::new();
    server.stdout.unwrap().read_to_string(&mut log).unwrap();
    assert!(log.contains("listening"), "{log}");
    assert!(!log.contains(data.path().to_str().unwrap()), "{log}");
}

#[test]
fn a_running_server_takes_a_file_and_its_queue_can_no_longer_be_removed() {
    let free = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let data = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let source = input.path().join("secret-name.txt");
    fs::write(&source, "secret-content").unwrap();
    let configuration = format!(
        "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n\
         [[input]]\nid = \"scans\"\npath = \"{}\"\nqueue = \"inbox\"\n\
         scan_interval = 2\nquiet_period = 5\n",
        input.path().display()
    );
    assert!(import(data.path(), configuration.as_bytes()).success);

    let mut server = pointsman(&port.to_string())
        .env(DATA, data.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let taken = wait_until(|| !source.exists());
    let page = taken.then(|| page(port, "/queues/inbox"));
    let refused = import(data.path(), b"schema = 1");
    let signalled = Command::new("kill")
        .args(["-TERM", &server.id().to_string()])
        .status();
    let stopped = wait_until(|| server.try_wait().unwrap().is_some());
    let _ = server.kill();
    assert!(signalled.unwrap().success() && stopped);

    assert!(taken, "the file is still there");
    assert!(page.unwrap().contains("secret-name.txt"));
    assert!(!refused.success);
    let message = "error state.in_use: The queue inbox cannot be removed or renamed: 1 document";
    assert!(refused.stderr.contains(message), "{}", refused.stderr);

    let mut log = String::new();
    server.stdout.unwrap().read_to_string(&mut log).unwrap();
    assert!(log.contains("document"), "{log}");
    for secret in [
        "secret",
        data.path().to_str().unwrap(),
        input.path().to_str().unwrap(),
    ] {
        assert!(!log.contains(secret), "{log}");
    }
}

/// Runs the server until the condition holds, stops it, and returns its log.
fn serve_until(data: &Path, condition: impl Fn(u16) -> bool) -> String {
    let free = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let mut server = pointsman(&port.to_string())
        .env(DATA, data)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let held =
        wait_until(|| TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok() && condition(port));
    let signalled = Command::new("kill")
        .args(["-TERM", &server.id().to_string()])
        .status();
    let stopped = wait_until(|| server.try_wait().unwrap().is_some());
    let _ = server.kill();
    assert!(signalled.unwrap().success() && stopped);
    let mut log = String::new();
    server.stdout.unwrap().read_to_string(&mut log).unwrap();
    assert!(held, "{log}");
    log
}

#[test]
fn a_server_started_on_a_snapshot_holds_its_documents() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name| folder.path().join(name);
    let (data, input) = (path("secret-data"), path("secret-input"));
    fs::create_dir(&data).unwrap();
    fs::create_dir(&input).unwrap();
    fs::write(input.join("secret-name.txt"), "secret-content").unwrap();
    let configuration = format!(
        "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n\
         [[input]]\nid = \"scans\"\npath = \"{}\"\nqueue = \"inbox\"\n\
         scan_interval = 2\nquiet_period = 5\n",
        input.display()
    );
    assert!(import(&data, configuration.as_bytes()).success);
    let taken = |port| page(port, "/queues/inbox").contains("secret-name.txt");
    let mut log = serve_until(&data, taken);
    // The first start wrote a snapshot without the document.
    fs::remove_dir_all(data.join("snapshot")).unwrap();
    let snapshot = data.join("snapshot");
    log += &serve_until(&data, |_| snapshot.exists());

    let restored = path("secret-restored");
    fs::rename(snapshot, &restored).unwrap();
    // The repair command leaves the hold to the server.
    assert!(
        import(
            &restored,
            format!("{configuration}ignore = [\"x\"]\n").as_bytes()
        )
        .success
    );
    let is_held = |port| page(port, "/config").contains("1 document is held after a restore.");
    for _ in 0..2 {
        log += &serve_until(&restored, is_held);
    }
    let count = |kind: &str| -> i64 {
        rusqlite::Connection::open(restored.join("pointsman.db"))
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM journal_events WHERE kind = ?1",
                [kind],
                |row| row.get(0),
            )
            .unwrap()
    };
    assert_eq!((count("document.held"), count("system.restored")), (1, 1));
    assert!(log.contains("snapshot written"), "{log}");
    assert!(!log.contains("secret"), "{log}");
}

#[test]
fn unusable_data_folder_stops_the_start_and_names_the_variable() {
    let parent = tempfile::tempdir().unwrap();
    let missing = parent.path().join("missing");
    let file = parent.path().join("file");
    fs::write(&file, "").unwrap();
    let read_only = parent.path().join("read-only");
    fs::create_dir(&read_only).unwrap();
    fs::set_permissions(&read_only, fs::Permissions::from_mode(0o555)).unwrap();

    for folder in [missing.as_path(), &file, &read_only, Path::new("")] {
        let output = pointsman("8080").env(DATA, folder).output().unwrap();
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{folder:?}");
        assert!(message.contains(DATA), "{folder:?}: {message}");
    }
    assert!(!missing.exists());
}

#[test]
fn newer_database_stops_the_start_and_names_the_versions() {
    let data = tempfile::tempdir().unwrap();
    assert!(import(data.path(), b"schema = 1").success);
    rusqlite::Connection::open(data.path().join("pointsman.db"))
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    let output = pointsman("8080").env(DATA, data.path()).output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(message.contains("version 99"), "{message}");
}

#[test]
fn a_migration_that_fails_stops_the_start_and_says_so() {
    let data = tempfile::tempdir().unwrap();
    assert!(import(data.path(), b"schema = 1").success);
    // The last migration finds its table there already.
    let database = rusqlite::Connection::open(data.path().join("pointsman.db")).unwrap();
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    database
        .pragma_update(None, "user_version", version - 1)
        .unwrap();
    let output = pointsman("8080").env(DATA, data.path()).output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    let told = format!("could not be brought to version {version}, and stays as it was");
    assert!(message.contains(&told), "{message}");
    assert!(!message.contains(DATA), "{message}");
    let after: i64 = database
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(after, version - 1);
}

#[test]
fn damaged_database_is_not_blamed_on_the_folder() {
    let data = tempfile::tempdir().unwrap();
    std::fs::write(data.path().join("pointsman.db"), [b'x'; 4096]).unwrap();
    let refused = import(data.path(), b"schema = 1");
    assert!(!refused.success);
    assert!(
        refused.stderr.contains("the database failed"),
        "{}",
        refused.stderr
    );
    assert!(!refused.stderr.contains(DATA), "{}", refused.stderr);
}

#[test]
fn import_command_reports_every_error_and_stores_only_a_valid_file() {
    let data = tempfile::tempdir().unwrap();
    let refused = import(data.path(), b"schema = 99\ntypo = 1\n");
    assert!(!refused.success);
    for text in [
        "line 1, schema: error schema.unsupported: Schema 99 is not supported",
        "    schema = 99",
        "line 2, typo: error key.unknown: Unknown key typo.",
        "The file has 2 errors. Nothing was imported.",
    ] {
        assert!(refused.stderr.contains(text), "{text}: {}", refused.stderr);
    }

    // A mail server without its sender and recipient, and an address with a password, which
    // is not repeated.
    let mail = b"schema = 1\naddress = \"https://someone:hunter2@pointsman.example.org\"\n\
                 [smtp]\nhost = \"mail.example.org\"\n";
    let refused = import(data.path(), mail);
    assert!(!refused.success);
    for text in [
        "line 2, address: error address.credentials: The address must not hold a user name",
        "line 3, smtp.recipient: error key.missing",
        "line 3, smtp.sender: error key.missing",
        "The file has 3 errors. Nothing was imported.",
    ] {
        assert!(refused.stderr.contains(text), "{text}: {}", refused.stderr);
    }
    let message = refused.stderr.lines().next().unwrap();
    assert!(!message.contains("hunter2"), "{message}");

    let example = include_bytes!("../examples/pointsman.toml");
    let added = import(data.path(), example);
    assert!(added.success, "{}", added.stderr);
    assert_eq!(added.stdout, "Imported. Active revision is now 1.\n");
    assert!(
        added.stderr.contains("warning path.missing_now"),
        "{}",
        added.stderr
    );

    let unchanged = import(data.path(), example);
    assert!(unchanged.success);
    assert_eq!(
        unchanged.stdout,
        "No change from the active configuration.\n"
    );

    for (file, message) in [
        (vec![b'#'; 1024 * 1024 + 1], "larger than 1 MiB"),
        (b"schema = 1 # \xff".to_vec(), "line 1: error toml.not_utf8"),
    ] {
        let refused = import(data.path(), &file);
        assert!(!refused.success);
        assert!(refused.stderr.contains(message), "{}", refused.stderr);
    }
}

#[test]
fn import_command_asks_for_an_option_before_anything_is_deleted_earlier() {
    let data = tempfile::tempdir().unwrap();
    let option = ["--confirm-purge"];
    let on = b"schema = 1\nstore.purge = true\n";
    let shorter = b"schema = 1\nstore.purge = true\nstore.retention_days = 8\n";
    for (file, told, number) in [(&on[..], "turns on", 1), (&shorter[..], "shortens", 2)] {
        let refused = import(data.path(), file);
        assert!(!refused.success);
        assert_eq!(refused.stdout, "");
        for text in [
            told,
            "No original would be deleted the next night.",
            "Nothing was imported.",
            "--confirm-purge",
        ] {
            assert!(refused.stderr.contains(text), "{text}: {}", refused.stderr);
        }
        // So it was not stored.
        let added = import_with(data.path(), file, &option);
        assert!(added.success, "{}", added.stderr);
        assert_eq!(
            added.stdout,
            format!("Imported. Active revision is now {number}.\n")
        );
    }
    let unknown = import_with(data.path(), on, &["--yes"]);
    assert!(unknown.stderr.contains("usage:"), "{}", unknown.stderr);
    assert!(!unknown.success);
}

fn wait_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        sleep(Duration::from_millis(50));
    }
    false
}
