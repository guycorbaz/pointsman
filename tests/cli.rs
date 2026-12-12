//! Runs the built binary: what only a real process can show.

use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn pointsman(port: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pointsman"));
    command.env("POINTSMAN_PORT", port);
    command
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

    let mut server = pointsman(&port.to_string()).spawn().unwrap();
    let healthy = wait_until(|| {
        pointsman(&port.to_string())
            .arg("healthcheck")
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    });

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
}

fn wait_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        sleep(Duration::from_millis(50));
    }
    false
}
