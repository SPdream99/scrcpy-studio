use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use std::os::windows::process::CommandExt;

pub type LogBuf = Arc<Mutex<Vec<String>>>;

/// CREATE_NO_WINDOW — keeps the console of the child invisible.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Keep at most this many lines in memory per instance.
const MAX_LINES: usize = 4000;
/// Supervisor poll interval.
const POLL_MS: u64 = 150;

#[derive(Debug)]
pub enum ProcEvent {
    Line { id: String, line: String },
    Exited { id: String, code: Option<i32>, error: Option<String> },
}

#[derive(Debug)]
pub enum ExitInfo {
    Code(i32),
    Signal,
    SpawnError(String),
}

#[derive(Clone, Debug)]
pub struct Running {
    pub pid: u32,
    pub started: Instant,
    pub stop: Arc<AtomicBool>,
    pub logs: LogBuf,
    pub log_path: PathBuf,
    pub warnings: Vec<String>,
}

type LogFile = Arc<Mutex<Option<File>>>;

/// Spawn scrcpy (hidden console), pipe stdout/stderr into the log buffer + file,
/// and start a supervisor thread that reports exit through `tx`.
pub fn launch(
    id: &str,
    exe: &Path,
    args: &[String],
    workdir: &Path,
    envs: &[(String, String)],
    log_path: &Path,
    tx: std::sync::mpsc::Sender<ProcEvent>,
) -> std::io::Result<Running> {
    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let logs: LogBuf = Arc::new(Mutex::new(Vec::new()));
    let file: LogFile = Arc::new(Mutex::new(
        OpenOptions::new().create(true).append(true).open(log_path).ok(),
    ));

    let header = format!("=== Scrcpy Studio launch {} {} ===", exe.display(), render_args(args));
    push_line(&logs, &file, &header);

    let mut cmd = Command::new(exe);
    cmd.args(args)
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    // Native process creation flags; no memory is shared with the child.
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            push_line(&logs, &file, &format!("spawn failed: {e}"));
            return Err(e);
        }
    };

    let pid = child.id();
    let stop = Arc::new(AtomicBool::new(false));

    if let Some(out) = child.stdout.take() {
        spawn_reader(id.to_string(), out, logs.clone(), file.clone(), tx.clone());
    }
    if let Some(err) = child.stderr.take() {
        spawn_reader(id.to_string(), err, logs.clone(), file.clone(), tx.clone());
    }

    let stop_sup = stop.clone();
    let id_sup = id.to_string();
    let tx_sup = tx;
    let _ = std::thread::Builder::new()
        .name(format!("proc-sup-{id}"))
        .spawn(move || {
            let mut killed = false;
            loop {
                if !killed && stop_sup.load(Ordering::SeqCst) {
                    killed = true;
                    let _ = child.kill();
                }
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {}
                    Err(e) => {
                        let _ = tx_sup.send(ProcEvent::Exited {
                            id: id_sup,
                            code: None,
                            error: Some(e.to_string()),
                        });
                        return;
                    }
                }
                std::thread::sleep(Duration::from_millis(POLL_MS));
            }

            let (code, error) = match child.wait() {
                Ok(status) => (status.code(), None),
                Err(e) => (None, Some(e.to_string())),
            };
            let _ = tx_sup.send(ProcEvent::Exited { id: id_sup, code, error });
        });

    Ok(Running {
        pid,
        started: Instant::now(),
        stop,
        logs,
        log_path: log_path.to_path_buf(),
        warnings: Vec::new(),
    })
}

/// Set the stop flag; the supervisor kills the process and reports exit.
pub fn stop(r: &Running) {
    r.stop.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Hard-kill a process tree by pid (fallback when the supervisor is unavailable).
pub fn stop_pid(pid: u32) {
    if pid == 0 {
        return;
    }
    let mut cmd = Command::new("taskkill");
    cmd.arg("/PID")
        .arg(pid.to_string())
        .arg("/T")
        .arg("/F")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Native process creation flags only.
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}

fn spawn_reader<R: Read + Send + 'static>(
    id: String,
    stream: R,
    logs: LogBuf,
    file: LogFile,
    tx: Sender<ProcEvent>,
) {
    let _ = std::thread::Builder::new()
        .name(format!("proc-log-{id}"))
        .spawn(move || {
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };
                push_line(&logs, &file, &line);
                // Receiver gone: keep draining so the child never blocks on a full pipe.
                let _ = tx.send(ProcEvent::Line {
                    id: id.clone(),
                    line,
                });
            }
        });
}

fn push_line(logs: &LogBuf, file: &LogFile, line: &str) {
    if let Ok(mut buf) = logs.lock() {
        while buf.len() >= MAX_LINES {
            buf.remove(0);
        }
        buf.push(line.to_string());
    }
    if let Ok(mut guard) = file.lock() {
        if let Some(f) = guard.as_mut() {
            let _ = writeln!(f, "[{}] {}", stamp(), line);
        }
    }
}

/// Current UTC wall clock as HH:MM:SS (log timestamps only).
fn stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let rem = secs % 86_400;
    format!("{:02}:{:02}:{:02}", rem / 3600, (rem % 3600) / 60, rem % 60)
}

fn render_args(args: &[String]) -> String {
    args.iter().map(|a| crate::util::quote(a)).collect::<Vec<_>>().join(" ")
}
