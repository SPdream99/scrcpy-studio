use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

/// A line longer than this is truncated (protocol is one short command per connection).
const MAX_LINE: u64 = 4096;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(400);
/// A client that connects but never sends is dropped after this.
const READ_TIMEOUT: Duration = Duration::from_secs(2);

pub fn port_file() -> PathBuf {
    crate::model::data_dir().join("ipc.port")
}

/// Bind 127.0.0.1 on an ephemeral port, persist it, and forward received lines to `tx`.
/// The listener also repaints the egui context so the UI reacts immediately.
pub fn start(ctx: egui::Context, tx: std::sync::mpsc::Sender<String>) -> Option<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();

    let path = port_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok()?;
    }
    std::fs::write(&path, port.to_string()).ok()?;

    std::thread::Builder::new()
        .name("ipc-listener".into())
        .spawn(move || {
            for conn in listener.incoming() {
                let stream = match conn {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let ctx = ctx.clone();
                let tx = tx.clone();
                let _ = std::thread::Builder::new()
                    .name("ipc-conn".into())
                    .spawn(move || handle_conn(stream, ctx, tx));
            }
        })
        .ok()?;

    Some(port)
}

fn handle_conn(stream: TcpStream, ctx: egui::Context, tx: Sender<String>) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut reader = BufReader::new(stream).take(MAX_LINE);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let msg = line.trim().to_string();
    if msg.is_empty() {
        return;
    }
    let _ = tx.send(msg);
    ctx.request_repaint();
}

/// Send one line to an already-running instance. False when nobody listens.
pub fn send(command: &str) -> bool {
    let port = match std::fs::read_to_string(port_file()) {
        Ok(text) => match text.trim().parse::<u16>() {
            Ok(p) if p != 0 => p,
            _ => return false,
        },
        Err(_) => return false,
    };

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let _ = stream.set_write_timeout(Some(CONNECT_TIMEOUT));

    let mut payload = String::with_capacity(command.len() + 1);
    payload.push_str(command);
    payload.push('\n');

    match stream.write_all(payload.as_bytes()) {
        Ok(()) => stream.flush().is_ok(),
        Err(_) => false,
    }
}
