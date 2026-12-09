//! The Android terminal: the shell lives in Termux, another UID, so each terminal is a loopback connection to
//! `android/termux/pty-daemon.js` there, which owns the PTY and streams its output back. One connection per terminal:
//! the first line opens it, then input/resize/kill lines; `{pid}`, `{data}` and `{exit}` come back.

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use futures::channel::mpsc::UnboundedSender;

use crate::android_entry::{TERMUX_EXTHOST, TERMUX_HOME};

pub enum PtyEvent {
    Data(Vec<u8>),
    /// The process exited, with its exit code; `None` when the daemon connection dropped first.
    Exit(Option<i32>),
}

pub struct Pty {
    stream: TcpStream,
    pub pid: i32,
    /// The launch directory: Termux's `/proc` is not readable from here, so the shell's later cwd arrives over OSC 7.
    cwd: String,
}

/// The daemon's loopback port, started on the first terminal; cleared when the daemon turns out to be gone.
static PORT: Mutex<Option<u16>> = Mutex::new(None);

impl Pty {
    pub fn spawn(executable: &Path, args: &[String], cwd: &Path, env: &HashMap<String, String>, cols: u16, rows: u16, events: UnboundedSender<PtyEvent>) -> io::Result<Pty> {
        let stream = match connect(daemon_port()?) {
            Ok(stream) => stream,
            // Termux may have been killed since; start a fresh daemon once.
            Err(_) => {
                *PORT.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
                connect(daemon_port()?)?
            }
        };
        stream.set_nodelay(true)?;
        let launch = serde_json::json!({
            "file": executable.to_string_lossy(),
            "args": args,
            "cwd": cwd.to_string_lossy(),
            "env": env,
            "cols": cols,
            "rows": rows,
        });
        writeln!(&stream, "{launch}")?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let reply: serde_json::Value = serde_json::from_str(&line).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let pid = reply["pid"].as_i64().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("pty daemon: {line}")))? as i32;
        std::thread::Builder::new().name("pty-read".into()).spawn(move || {
            let base64 = base64::engine::general_purpose::STANDARD;
            let mut exited = false;
            for line in reader.lines() {
                let Ok(line) = line else { break };
                let Ok(message) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
                match message["data"].as_str() {
                    Some(data) => {
                        if events.unbounded_send(PtyEvent::Data(base64.decode(data).unwrap_or_default())).is_err() {
                            return;
                        }
                    }
                    None => {
                        exited = true;
                        let _ = events.unbounded_send(PtyEvent::Exit(message["exit"].as_i64().map(|code| code as i32)));
                        break;
                    }
                }
            }
            if !exited {
                let _ = events.unbounded_send(PtyEvent::Exit(None));
            }
        })?;
        Ok(Pty { stream, pid, cwd: cwd.to_string_lossy().into_owned() })
    }

    pub fn write(&mut self, data: &[u8]) {
        let input = serde_json::json!({ "input": base64::engine::general_purpose::STANDARD.encode(data) });
        let _ = writeln!(&self.stream, "{input}");
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        let resize = serde_json::json!({ "resize": [cols, rows] });
        let _ = writeln!(&self.stream, "{resize}");
    }

    /// node-pty `kill(signal)`, SIGHUP by default; the daemon signals the Termux process.
    pub fn kill(&self, signal: i32) {
        let kill = serde_json::json!({ "kill": signal });
        let _ = writeln!(&self.stream, "{kill}");
    }

    /// childProcessMonitor.ts `hasChildProcesses`; shortcut: Termux's `/proc` is unreadable here, so false, stop the
    /// process polling if the release badge matters.
    pub fn has_child_processes(&self) -> bool {
        false
    }

    /// node-pty `process`; shortcut: no Termux `/proc` access, the title falls back to the launch name.
    pub fn foreground_process(&self) -> Option<String> {
        None
    }

    pub fn cwd(&self) -> Option<String> {
        Some(self.cwd.clone())
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        self.kill(libc::SIGHUP);
    }
}

/// Starts the daemon on a free loopback port the first time a terminal opens.
fn daemon_port() -> io::Result<u16> {
    let mut current = PORT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(port) = *current {
        return Ok(port);
    }
    let port = std::net::TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    launch_daemon(port)?;
    *current = Some(port);
    Ok(port)
}

fn launch_daemon(port: u16) -> io::Result<()> {
    use jni::objects::JValue;
    let started = gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        let class = gpui_android::android::jni::find_app_class(env, "dev.gpui.mobile.TermuxHost")?;
        let port = env.new_string(port.to_string()).map_err(|error| error.to_string())?;
        let script = env.new_string(format!("{TERMUX_EXTHOST}/run-pty-daemon.sh")).map_err(|error| error.to_string())?;
        let workdir = env.new_string(TERMUX_HOME).map_err(|error| error.to_string())?;
        let result = env.call_static_method(
            &class,
            jni::jni_str!("startPtyDaemon"),
            jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z"),
            &[JValue::Object(&activity), JValue::Object(&port), JValue::Object(&script), JValue::Object(&workdir)],
        );
        match result {
            Ok(value) => value.z().map_err(|error| error.to_string()),
            Err(error) => {
                env.exception_clear();
                Err(error.to_string())
            }
        }
    })
    .map_err(|error| io::Error::other(format!("Termux RUN_COMMAND: {error}")))?;
    if !started {
        return Err(io::Error::other("Termux RUN_COMMAND was not accepted"));
    }
    Ok(())
}

/// Termux starts Bun asynchronously; poll its loopback port for a few seconds.
fn connect(port: u16) -> io::Result<TcpStream> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(stream) => return Ok(stream),
            Err(error) if Instant::now() < deadline => {
                let _ = error;
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => return Err(error),
        }
    }
}
