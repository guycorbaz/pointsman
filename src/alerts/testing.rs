//! A mail server that runs inside a test: it speaks enough of the protocol to take an
//! email over an encrypted connection, and can be told to refuse or to stay silent. No test
//! talks to a real mail server.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use lettre::transport::smtp::client::Certificate;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

use crate::config::{Security, SmtpSettings};

/// What the server does with the next connections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Accept,
    /// Refuses the recipient, in words that no page may repeat.
    RefuseMessage,
    /// Closes each connection before a word.
    Down,
    /// Takes each connection and says nothing.
    Silent,
    /// Offers no encryption.
    NoEncryption,
}

/// What the server refuses a recipient with. No page and no log may hold it.
pub const REFUSAL: &str = "550 5.1.1 no mailbox for secret-recipient";

/// An email that the server accepted.
#[derive(Clone, Debug)]
pub struct Received {
    pub from: String,
    pub to: Vec<String>,
    /// The headers and the body, as sent.
    pub data: String,
    pub was_encrypted: bool,
    /// Who signed in.
    pub user: Option<String>,
}

#[derive(Default)]
struct State {
    mode: Option<Mode>,
    /// The only user name and password that sign in, when there are any.
    sign_in: Option<(String, String)>,
    received: Vec<Received>,
    /// Every line that came over a connection without encryption.
    in_clear: Vec<String>,
    connections: usize,
}

pub struct FakeServer {
    pub port: u16,
    security: Security,
    state: Arc<Mutex<State>>,
}

/// The certificate of the test servers and its key, made once for the run. It is for the
/// address 127.0.0.1 only.
fn identity() -> &'static (Vec<u8>, Vec<u8>) {
    static IDENTITY: OnceLock<(Vec<u8>, Vec<u8>)> = OnceLock::new();
    IDENTITY.get_or_init(new_identity)
}

fn new_identity() -> (Vec<u8>, Vec<u8>) {
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_owned()]).unwrap();
    (made.cert.der().to_vec(), made.signing_key.serialize_der())
}

/// The certificate that the sender trusts in a test build, beside those of the system.
pub fn trusted_certificate() -> Certificate {
    Certificate::from_der(identity().0.clone()).unwrap()
}

/// The mail settings that reach this server.
pub fn settings(server: &FakeServer) -> SmtpSettings {
    SmtpSettings {
        host: "127.0.0.1".to_owned(),
        port: server.port.into(),
        security: server.security,
        user: None,
        sender: "pointsman@example.org".to_owned(),
        recipient: "admin@example.org".to_owned(),
    }
}

impl FakeServer {
    /// A server whose certificate the sender trusts.
    pub fn start(security: Security) -> Self {
        Self::start_with(security, identity().clone())
    }

    /// A server whose certificate nobody signed but itself, and that nobody trusts.
    pub fn start_self_signed(security: Security) -> Self {
        Self::start_with(security, new_identity())
    }

    fn start_with(security: Security, (certificate, key): (Vec<u8>, Vec<u8>)) -> Self {
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key));
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(certificate)], key)
            .unwrap();
        let tls = Arc::new(tls);
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(Mutex::new(State::default()));
        let shared = state.clone();
        // The thread ends with the test process.
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (state, tls) = (shared.clone(), tls.clone());
                thread::spawn(move || serve(stream, security, &state, tls));
            }
        });
        Self {
            port,
            security,
            state,
        }
    }

    pub fn set(&self, mode: Mode) {
        self.state.lock().unwrap().mode = Some(mode);
    }

    /// From now on, only this user name and this password sign in.
    pub fn expect_sign_in(&self, user: &str, password: &str) {
        self.state.lock().unwrap().sign_in = Some((user.to_owned(), password.to_owned()));
    }

    pub fn received(&self) -> Vec<Received> {
        self.state.lock().unwrap().received.clone()
    }

    pub fn heard_in_clear(&self) -> Vec<String> {
        self.state.lock().unwrap().in_clear.clone()
    }

    /// How many connections came.
    pub fn connections(&self) -> usize {
        self.state.lock().unwrap().connections
    }
}

trait Channel: Read + Write {}
impl<T: Read + Write> Channel for T {}

fn serve(stream: TcpStream, security: Security, state: &Mutex<State>, tls: Arc<ServerConfig>) {
    let mode = {
        let mut state = state.lock().unwrap();
        state.connections += 1;
        state.mode.unwrap_or(Mode::Accept)
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    match mode {
        Mode::Down => return,
        Mode::Silent => {
            // Until the other side gives up.
            let _ = (&stream).read(&mut [0; 1]);
            return;
        }
        _ => {}
    }
    let encrypted = |stream: TcpStream| {
        let connection = ServerConnection::new(tls.clone()).unwrap();
        StreamOwned::new(connection, stream)
    };
    if security == Security::Tls {
        talk(&mut encrypted(stream), (true, true), mode, state);
        return;
    }
    let mut stream = stream;
    if talk(&mut stream, (false, true), mode, state) == After::Encrypt {
        talk(&mut encrypted(stream), (true, false), mode, state);
    }
}

#[derive(PartialEq, Eq)]
enum After {
    Close,
    Encrypt,
}

/// One line, without its end; `None` when the connection ended.
fn line(channel: &mut dyn Channel) -> Option<String> {
    let mut line = Vec::new();
    let mut byte = [0];
    loop {
        match channel.read(&mut byte) {
            Ok(1) if byte[0] == b'\n' => break,
            Ok(1) => line.push(byte[0]),
            _ => return None,
        }
    }
    Some(String::from_utf8_lossy(&line).trim_end().to_owned())
}

fn talk(
    channel: &mut dyn Channel,
    (is_encrypted, greets): (bool, bool),
    mode: Mode,
    state: &Mutex<State>,
) -> After {
    let say = |channel: &mut dyn Channel, text: &str| {
        let _ = channel.write_all(format!("{text}\r\n").as_bytes());
        let _ = channel.flush();
    };
    let mut email = Received {
        from: String::new(),
        to: Vec::new(),
        data: String::new(),
        was_encrypted: is_encrypted,
        user: None,
    };
    // After STARTTLS the client speaks first.
    if greets {
        say(channel, "220 mail.test ESMTP");
    }
    loop {
        let Some(command) = line(channel) else {
            return After::Close;
        };
        if !is_encrypted {
            state.lock().unwrap().in_clear.push(command.clone());
        }
        let (verb, rest) = command.split_once(' ').unwrap_or((&command, ""));
        match verb.to_ascii_uppercase().as_str() {
            "EHLO" => {
                say(channel, "250-mail.test");
                if !is_encrypted && mode != Mode::NoEncryption {
                    say(channel, "250-STARTTLS");
                }
                if is_encrypted {
                    say(channel, "250-AUTH PLAIN");
                }
                say(channel, "250 8BITMIME");
            }
            "STARTTLS" if !is_encrypted && mode != Mode::NoEncryption => {
                say(channel, "220 go ahead");
                return After::Encrypt;
            }
            "AUTH" => {
                let typed = rest.strip_prefix("PLAIN ").map(decode).unwrap_or_default();
                let mut parts = typed.split('\0').skip(1);
                let (user, password) = (parts.next(), parts.next());
                let expected = state.lock().unwrap().sign_in.clone();
                let is_known = expected.is_some_and(|(known, secret)| {
                    Some(known.as_str()) == user && Some(secret.as_str()) == password
                });
                if is_known {
                    email.user = user.map(str::to_owned);
                    say(channel, "235 2.7.0 welcome");
                } else {
                    say(channel, "535 5.7.8 no such user secret-user");
                }
            }
            "MAIL" => {
                email.from = between_angles(rest);
                say(channel, "250 ok");
            }
            "RCPT" if mode == Mode::RefuseMessage => say(channel, REFUSAL),
            "RCPT" => {
                email.to.push(between_angles(rest));
                say(channel, "250 ok");
            }
            "DATA" => {
                say(channel, "354 go ahead");
                loop {
                    match line(channel) {
                        None => return After::Close,
                        Some(end) if end == "." => break,
                        Some(text) => {
                            email.data += &text;
                            email.data.push('\n');
                        }
                    }
                }
                state.lock().unwrap().received.push(email.clone());
                say(channel, "250 2.0.0 taken");
            }
            "QUIT" => {
                say(channel, "221 bye");
                return After::Close;
            }
            _ => say(channel, "250 ok"),
        }
    }
}

fn between_angles(text: &str) -> String {
    let inside = text
        .split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'));
    inside.map_or_else(String::new, |(address, _)| address.to_owned())
}

/// Reads base64, as the sign-in sends the user name and the password.
fn decode(text: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    let (mut bits, mut count) = (0_u32, 0);
    for byte in text.bytes() {
        let Some(value) = ALPHABET.iter().position(|known| *known == byte) else {
            continue;
        };
        bits = (bits << 6) | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
