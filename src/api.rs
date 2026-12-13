//! Local HTTP API + MCP (JSON-RPC 2.0) endpoint for Scrcpy Studio.
//!
//! The GUI owns all state, so HTTP threads never touch `AppState` directly: every request becomes
//! an `ApiCall` on a channel, the UI thread executes it and replies on a oneshot channel.

use crate::app::AppState;
use crate::i18n::t;
use crate::model::{self, InstanceCfg, Mode};
use crate::options;
use crate::util;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::Duration;

pub const APP_ID: &str = "scrcpy-studio";

#[derive(Clone, Debug)]
pub struct ApiInfo {
    pub port: u16,
    pub token: String,
}

#[derive(Debug)]
pub struct ApiCall {
    pub method: String,
    pub path: String,
    pub query: String,
    pub body: String,
    pub reply: Sender<ApiResponse>,
}

#[derive(Debug)]
pub struct ApiResponse {
    pub status: u16,
    pub body: String,
}

impl ApiResponse {
    pub fn json(status: u16, v: Value) -> Self {
        ApiResponse { status, body: v.to_string() }
    }
    pub fn err(status: u16, msg: impl Into<String>) -> Self {
        ApiResponse::json(status, json!({ "error": msg.into() }))
    }
    pub fn empty(status: u16) -> Self {
        ApiResponse { status, body: String::new() }
    }
}

pub fn api_file() -> PathBuf {
    model::data_dir().join("api.json")
}

fn new_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}{:x}", nanos, std::process::id())
}

/// Start the loopback API server. Returns the port + token, or None when binding fails.
pub fn start(tx: Sender<ApiCall>, ctx: egui::Context, stop: Arc<AtomicBool>) -> Option<ApiInfo> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let token = new_token();
    let info = ApiInfo { port, token: token.clone() };
    listener.set_nonblocking(true).ok()?;

    let bridge = install_bridge();
    let cfg = json!({
        "app": APP_ID,
        "enabled": true,
        "version": model::APP_VERSION,
        "port": port,
        "token": token,
        "pid": std::process::id(),
        "bridge": bridge.map(|p| p.to_string_lossy().to_string()),
        "mcp_url": format!("http://127.0.0.1:{port}/mcp"),
    });
    let _ = std::fs::create_dir_all(model::data_dir());

    let token2 = token.clone();
    let port_num = port;
    let cfg_text = serde_json::to_string_pretty(&cfg).unwrap_or_default();
    std::thread::Builder::new()
        .name("scrcpy-studio-api".into())
        .spawn(move || {
            loop {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                match listener.accept() {
                    Ok((stream, _)) => {
                        let tx = tx.clone();
                        let ctx = ctx.clone();
                        let token = token2.clone();
                        std::thread::spawn(move || {
                            handle_conn(stream, tx, ctx, token);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(80));
                    }
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(150));
                    }
                }
            }
            // Only clear the marker when it still describes this stopped server.
            if let Ok(text) = std::fs::read_to_string(api_file()) {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if v["port"].as_u64() == Some(port_num as u64) {
                        write_disabled();
                    }
                }
            }
        })
        .ok()?;
    // Publish api.json only after the accept loop exists, so clients never race a half-started server.
    let _ = std::fs::write(api_file(), cfg_text);
    Some(info)
}

/// Marker written when MCP/API is switched off in Settings.
pub fn write_disabled() {
    let _ = std::fs::create_dir_all(model::data_dir());
    let cfg = json!({
        "app": APP_ID,
        "enabled": false,
        "version": model::APP_VERSION,
        "pid": std::process::id(),
        "hint": "MCP is disabled in Scrcpy Studio → Settings → MCP",
    });
    let _ = std::fs::write(api_file(), serde_json::to_string_pretty(&cfg).unwrap_or_default());
}

/// Remove api.json only when it still describes the given port.
pub fn clear_file(port: u16) {
    if let Ok(text) = std::fs::read_to_string(api_file()) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if v["port"].as_u64() == Some(port as u64) {
                let _ = std::fs::remove_file(api_file());
            }
        }
    }
}

/// Copy the stdio MCP bridge next to the app data so external clients always find one stable path.
pub fn install_bridge() -> Option<PathBuf> {
    let dir = model::data_dir().join("mcp");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("scrcpy-studio.mjs");
    let script = include_str!("../mcp/scrcpy-studio.mjs");
    if std::fs::read_to_string(&path).map(|s| s != script).unwrap_or(true) {
        std::fs::write(&path, script).ok()?;
    }
    Some(path)
}

struct HttpReq {
    method: String,
    path: String,
    query: String,
    headers: HashMap<String, String>,
    body: String,
}

fn read_req(stream: &mut TcpStream) -> Option<HttpReq> {
    stream.set_read_timeout(Some(Duration::from_secs(20))).ok();
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let parts: Vec<&str> = line.trim_end().split_whitespace().collect();
    if parts.len() < 2 {
        return None;
    }
    let method = parts[0].to_ascii_uppercase();
    let target = parts[1].to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };
    let mut headers = HashMap::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).ok()? == 0 {
            break;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
        if headers.len() > 64 {
            break;
        }
    }
    let len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(4 * 1024 * 1024);
    let mut body = vec![0u8; len];
    if len > 0 {
        reader.read_exact(&mut body).ok()?;
    }
    Some(HttpReq {
        method,
        path,
        query,
        headers,
        body: String::from_utf8_lossy(&body).to_string(),
    })
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        409 => "Conflict",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "OK",
    }
}

fn write_resp(mut stream: TcpStream, status: u16, body: &str) {
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason(status),
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

fn qparam(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else { continue };
        if k == key {
            return Some(v.replace('+', " "));
        }
    }
    None
}

fn handle_conn(mut stream: TcpStream, tx: Sender<ApiCall>, ctx: egui::Context, token: String) {
    let Some(req) = read_req(&mut stream) else { return };
    if req.method == "OPTIONS" {
        write_resp(stream, 204, "");
        return;
    }

    let auth_header = req
        .headers
        .get("authorization")
        .map(|v| v.trim_start_matches("Bearer ").trim().to_string())
        .or_else(|| req.headers.get("x-api-token").cloned())
        .or_else(|| qparam(&req.query, "token"));
    let authorized = auth_header.as_deref() == Some(token.as_str());

    if req.path == "/health" {
        write_resp(stream, 200, &json!({ "ok": true, "app": APP_ID }).to_string());
        return;
    }
    if !authorized {
        write_resp(
            stream,
            401,
            &json!({
                "error": "unauthorized",
                "hint": "Send Authorization: Bearer <token>. Token is in %APPDATA%\\ScrcpyStudio\\api.json"
            })
            .to_string(),
        );
        return;
    }

    // MCP notifications (no id) are fire-and-forget.
    if req.path == "/mcp" {
        if let Ok(v) = serde_json::from_str::<Value>(&req.body) {
            if v.get("id").is_none() && v.get("method").is_some() {
                write_resp(stream, 202, "");
                return;
            }
        }
    }

    let timeout = if req.path.contains("/apps") || req.path == "/api/devices/info" {
        Duration::from_secs(60)
    } else {
        Duration::from_secs(45)
    };
    let (rtx, rrx) = channel();
    let call = ApiCall {
        method: req.method.clone(),
        path: req.path.clone(),
        query: req.query.clone(),
        body: req.body.clone(),
        reply: rtx,
    };
    if tx.send(call).is_err() {
        write_resp(stream, 503, &ApiResponse::err(503, "UI is not running").body);
        return;
    }
    ctx.request_repaint();
    match rrx.recv_timeout(timeout) {
        Ok(resp) => write_resp(stream, resp.status, &resp.body),
        Err(_) => write_resp(stream, 504, &ApiResponse::err(504, "timeout waiting for the app").body),
    }
}

// ---------------------------------------------------------------------------------------------
// UI-thread side
// ---------------------------------------------------------------------------------------------

impl AppState {
    /// Turn the loopback MCP/API server on or off at runtime (Settings → MCP).
    pub fn set_api_enabled(&mut self, on: bool, ctx: &egui::Context) {
        use crate::app::ToastKind;
        if on {
            if self.api.is_none() {
                let stop = Arc::new(AtomicBool::new(false));
                match start(self.api_tx.clone(), ctx.clone(), stop.clone()) {
                    Some(info) => {
                        self.api = Some(info);
                        self.api_stop = Some(stop);
                    }
                    None => {
                        self.data.settings.api_enabled = false;
                        self.touch();
                        self.save_now();
                        self.toast_err(t(
                            self.lang(),
                            "Không mở được cổng loopback cho MCP.",
                            "Could not bind the MCP loopback port.",
                        ));
                        return;
                    }
                }
            }
            self.data.settings.api_enabled = true;
            self.touch();
            self.save_now();
            self.toast(t(self.lang(), "Đã bật MCP/API", "MCP/API enabled"), ToastKind::Success);
        } else {
            if let Some(stop) = &self.api_stop {
                stop.store(true, Ordering::SeqCst);
            }
            self.api = None;
            self.api_stop = None;
            write_disabled();
            self.data.settings.api_enabled = false;
            self.touch();
            self.save_now();
            self.toast(t(self.lang(), "Đã tắt MCP/API", "MCP/API disabled"), ToastKind::Info);
        }
    }

    pub fn process_api(&mut self, ctx: &egui::Context) {
        while let Ok(call) = self.api_rx.try_recv() {
            self.handle_api(call, ctx);
        }
    }

    fn handle_api(&mut self, call: ApiCall, ctx: &egui::Context) {
        let ApiCall { method, path, query, body, reply } = call;
        if path == "/mcp" {
            let resp = self.handle_mcp(&body, ctx);
            let _ = reply.send(resp);
            return;
        }
        if path == "/api/debug/screenshot" {
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let p = v["path"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| qparam(&query, "path"));
            self.request_screenshot(p, ctx, Some(reply));
            return;
        }
        let resp = self.handle_rest(&method, &path, &query, &body, ctx);
        let _ = reply.send(resp);
    }

    fn status_json(&self) -> Value {
        let core = self.active_core();
        json!({
            "app": APP_ID,
            "version": model::APP_VERSION,
            "core": core.map(|c| json!({
                "version": c.version,
                "exe": c.exe.to_string_lossy(),
                "source": format!("{:?}", c.source),
            })),
            "core_latest": self.update.as_ref().map(|u| u.version.clone()),
            "adb": self.adb.as_ref().map(|p| p.to_string_lossy().to_string()),
            "devices_ready": self.devices.iter().filter(|d| d.is_ready()).count(),
            "devices": self.devices.len(),
            "instances": self.data.instances.len(),
            "running": self.running.len(),
            "downloading": self.dl.as_ref().map(|d| json!({
                "version": d.version, "phase": d.phase, "done": d.done, "total": d.total
            })),
            "mcp": self.api.as_ref().map(|a| json!({ "url": format!("http://127.0.0.1:{}/mcp", a.port), "port": a.port })),
        })
    }

    fn instance_json(&self, cfg: &InstanceCfg) -> Value {
        let running = self.running.get(&cfg.id);
        let exit = self.exits.get(&cfg.id);
        let exe = self
            .active_core_exe()
            .unwrap_or_else(|| PathBuf::from("scrcpy.exe"));
        let built = options::build(cfg, self.help.as_ref(), &exe, None);
        json!({
            "id": cfg.id,
            "name": cfg.display_name(),
            "mode": cfg.mode.key(),
            "device": cfg.device,
            "app_package": cfg.app_pkg,
            "options": cfg.opts,
            "extra_args": cfg.extra_args,
            "record": cfg.record,
            "record_path": cfg.record_path,
            "auto_start": cfg.auto_start,
            "running": running.is_some(),
            "pid": running.map(|r| r.pid),
            "uptime_s": running.map(|r| r.started.elapsed().as_secs()),
            "exit_code": exit.and_then(|e| e.code),
            "error": exit.and_then(|e| e.err.clone()),
            "command": built.command,
            "warnings": built.warnings,
            "shortcut": if cfg.shortcut_path.is_empty() { Value::Null } else { json!(cfg.shortcut_path) },
        })
    }

    fn find_instance(&self, id: &str) -> Option<InstanceCfg> {
        self.data.instances.iter().find(|c| c.id == id).cloned()
    }

    fn cfg_from_json(&self, v: &Value) -> Result<InstanceCfg, String> {
        let mode = match v["mode"].as_str().unwrap_or("mirror") {
            "mirror" => Mode::Mirror,
            "new-display" | "new_display" | "newdisplay" | "virtual-display" => Mode::NewDisplay,
            "camera" => Mode::Camera,
            "app" | "start-app" => Mode::App,
            "record" | "record-only" => Mode::RecordOnly,
            "otg" => Mode::Otg,
            other => return Err(format!("unknown mode '{other}' (mirror|new-display|camera|app|record|otg)")),
        };
        let name = v["name"].as_str().unwrap_or("").trim().to_string();
        let device = v["device"].as_str().unwrap_or("").trim().to_string();
        let mut cfg = InstanceCfg::new(name, device, mode);
        let app = v["app_package"].as_str().or_else(|| v["app"].as_str()).unwrap_or("");
        cfg.app_pkg = app.trim().to_string();
        cfg.app_force_stop = v["force_stop"].as_bool().unwrap_or(false);
        cfg.record = v["record"].as_bool().unwrap_or(cfg.record);
        if let Some(p) = v["record_path"].as_str() {
            cfg.record_path = p.to_string();
        }
        if let Some(a) = v["extra_args"].as_str() {
            cfg.extra_args = a.to_string();
        }
        cfg.auto_start = v["auto_start"].as_bool().unwrap_or(false);
        if let Some(opts) = v["options"].as_object() {
            for (k, val) in opts {
                let key = k.trim_start_matches("--").to_string();
                match val {
                    Value::Bool(true) => {
                        cfg.opts.entry(key).or_default();
                    }
                    Value::Bool(false) | Value::Null => {
                        cfg.opts.remove(&key);
                    }
                    Value::String(s) if s.is_empty() => {
                        cfg.opts.insert(key, String::new());
                    }
                    Value::String(s) => {
                        cfg.opts.insert(key, s.clone());
                    }
                    Value::Number(n) => {
                        cfg.opts.insert(key, n.to_string());
                    }
                    _ => return Err(format!("option '{k}' must be a string, number, boolean or null")),
                }
            }
        }
        Ok(cfg)
    }

    fn handle_rest(&mut self, method: &str, path: &str, query: &str, body: &str, ctx: &egui::Context) -> ApiResponse {
        let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
        match (method, segments.as_slice()) {
            ("GET", ["api", "status"]) | ("GET", ["api"]) => {
                ApiResponse::json(200, self.status_json())
            }
            ("GET", ["api", "devices"]) => {
                let list: Vec<Value> = self
                    .devices
                    .iter()
                    .map(|d| {
                        json!({
                            "serial": d.serial,
                            "state": d.state,
                            "model": d.model,
                            "product": d.product,
                            "transport": d.transport,
                            "ready": d.is_ready(),
                        })
                    })
                    .collect();
                ApiResponse::json(200, json!({ "devices": list, "adb": self.adb.is_some() }))
            }
            ("GET", ["api", "devices", "info"]) => {
                let Some(serial) = qparam(query, "serial") else {
                    return ApiResponse::err(400, "missing ?serial=");
                };
                if let Some((info, _)) = self.device_info.get(&serial) {
                    return ApiResponse::json(200, json!({
                        "serial": serial, "model": info.model, "android": info.android, "sdk": info.sdk,
                        "size": info.size, "density": info.density, "battery": info.battery, "status": "ready"
                    }));
                }
                self.request_device_info(&serial, ctx);
                ApiResponse::json(200, json!({ "serial": serial, "status": "loading", "hint": "call again in ~1s" }))
            }
            ("GET", ["api", "instances"]) => {
                let list: Vec<Value> = self.data.instances.iter().map(|c| self.instance_json(c)).collect();
                ApiResponse::json(200, json!({ "instances": list }))
            }
            ("POST", ["api", "instances"]) => {
                let v: Value = match serde_json::from_str(body) {
                    Ok(v) => v,
                    Err(e) => return ApiResponse::err(400, format!("invalid JSON: {e}")),
                };
                match self.cfg_from_json(&v) {
                    Ok(cfg) => {
                        let id = cfg.id.clone();
                        self.data.instances.push(cfg.clone());
                        self.touch();
                        self.save_now();
                        ApiResponse::json(201, json!({ "instance": self.instance_json(&cfg), "id": id }))
                    }
                    Err(e) => ApiResponse::err(400, e),
                }
            }
            ("GET", ["api", "instances", id, "logs"]) => {
                let tail: usize = qparam(query, "tail").and_then(|s| s.parse().ok()).unwrap_or(300).min(4000);
                let lines = self
                    .logs
                    .get(*id)
                    .and_then(|b| b.lock().ok().map(|g| {
                        let start = g.len().saturating_sub(tail);
                        g[start..].to_vec()
                    }))
                    .unwrap_or_default();
                ApiResponse::json(200, json!({ "id": id, "lines": lines }))
            }
            ("POST", ["api", "instances", id, action]) => {
                if self.find_instance(id).is_none() {
                    return ApiResponse::err(404, format!("instance '{id}' not found"));
                }
                match *action {
                    "start" => {
                        self.launch_instance(id, ctx);
                        ApiResponse::json(200, json!({ "id": id, "running": self.running.contains_key(*id) }))
                    }
                    "stop" => {
                        self.stop_instance(id);
                        ApiResponse::json(200, json!({ "id": id, "stopping": true }))
                    }
                    "restart" => {
                        self.restart_instance(id, ctx);
                        ApiResponse::json(200, json!({ "id": id, "restarting": true }))
                    }
                    "duplicate" => {
                        self.duplicate_instance(id);
                        ApiResponse::json(200, json!({ "instances": self.data.instances.len() }))
                    }
                    "shortcut" => {
                        let start_menu = qparam(query, "target").as_deref() == Some("start_menu");
                        self.create_shortcut(id, start_menu);
                        let link = self
                            .find_instance(id)
                            .map(|c| c.shortcut_path)
                            .unwrap_or_default();
                        ApiResponse::json(200, json!({ "id": id, "shortcut": link }))
                    }
                    _ => ApiResponse::err(404, format!("unknown action '{action}'")),
                }
            }
            ("DELETE", ["api", "instances", id]) => {
                if self.find_instance(id).is_none() {
                    return ApiResponse::err(404, "instance not found");
                }
                self.delete_instance(id);
                ApiResponse::json(200, json!({ "deleted": id }))
            }
            ("GET", ["api", "apps"]) => {
                let Some(serial) = qparam(query, "serial") else {
                    return ApiResponse::err(400, "missing ?serial=");
                };
                let force = qparam(query, "refresh").as_deref() == Some("1");
                self.load_apps(&serial, force, ctx);
                let cache = self.apps.get(&serial);
                let apps: Vec<Value> = cache
                    .map(|c| {
                        c.apps
                            .iter()
                            .map(|a| json!({ "package": a.package, "label": a.label }))
                            .collect()
                    })
                    .unwrap_or_default();
                ApiResponse::json(200, json!({
                    "serial": serial,
                    "loading": cache.map(|c| c.loading).unwrap_or(true),
                    "error": cache.and_then(|c| c.error.clone()),
                    "apps": apps,
                }))
            }
            ("GET", ["api", "cores"]) => {
                let cores: Vec<Value> = self
                    .cores
                    .iter()
                    .map(|c| {
                        json!({
                            "version": c.version,
                            "exe": c.exe.to_string_lossy(),
                            "source": format!("{:?}", c.source),
                            "active": self.active_core().map(|a| a.exe == c.exe).unwrap_or(false),
                        })
                    })
                    .collect();
                ApiResponse::json(200, json!({
                    "cores": cores,
                    "latest": self.update.as_ref().map(|u| json!({ "version": u.version, "asset": u.asset_name, "size": u.size })),
                    "core_dir": self.data.settings.core_dir,
                }))
            }
            ("POST", ["api", "cores", "download"]) => {
                if self.dl.is_some() {
                    return ApiResponse::err(409, "a download is already running");
                }
                if self.update.is_none() {
                    self.check_update(ctx);
                    ApiResponse::json(202, json!({ "status": "checking", "hint": "call again to start the download" }))
                } else {
                    self.download_latest(ctx);
                    ApiResponse::json(202, json!({
                        "status": "downloading",
                        "version": self.update.as_ref().map(|u| u.version.clone()),
                    }))
                }
            }
            ("POST", ["api", "cores", "active"]) => {
                let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                let Some(p) = v["path"].as_str() else {
                    return ApiResponse::err(400, "body must be {\"path\": \"...scrcpy.exe\"}");
                };
                if !Path::new(p).exists() {
                    return ApiResponse::err(400, "path does not exist");
                }
                self.select_core(p.to_string(), ctx);
                ApiResponse::json(200, json!({ "active": p }))
            }
            ("GET", ["api", "mcp", "config"]) => {
                let bridge = self
                    .bridge_path
                    .clone()
                    .or_else(install_bridge)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| "scrcpy-studio.mjs".into());
                ApiResponse::json(200, json!({
                    "opencode": {
                        "$schema": "https://opencode.ai/config.json",
                        "mcp": { "scrcpy-studio": { "type": "local", "command": ["node", bridge], "enabled": true } }
                    },
                    "claude_desktop": {
                        "mcpServers": { "scrcpy-studio": { "command": "node", "args": [bridge] } }
                    },
                    "mcp_url": self.api.as_ref().map(|a| format!("http://127.0.0.1:{}/mcp", a.port)),
                }))
            }
            ("GET", ["api", "debug", "state"]) => ApiResponse::json(200, self.debug_state_json()),
            ("POST", ["api", "debug", "tab"]) => {
                let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                let tab = v["tab"].as_str().unwrap_or("");
                if tab.is_empty() {
                    return ApiResponse::err(400, "body must be {\"tab\": \"devices|instances|apps|core|settings\"}");
                }
                self.set_tab(tab);
                ApiResponse::json(200, self.debug_state_json())
            }
            ("POST", ["api", "debug", "scroll"]) => {
                let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                let target = v["target"].as_str().unwrap_or("main").to_string();
                let offset = v["offset"].as_f64().unwrap_or(0.0) as f32;
                self.pending_scroll = Some((target.clone(), offset.max(0.0)));
                ApiResponse::json(200, json!({ "target": target, "offset": offset }))
            }
            ("POST", ["api", "debug", "editor"]) => {
                let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                if v["close"].as_bool().unwrap_or(false) {
                    self.ui.editor = None;
                } else if let Some(id) = v["id"].as_str() {
                    self.open_edit_instance(id);
                } else if let Some(mode) = v["mode"].as_str() {
                    let key: String = mode.chars().filter(|c| *c != '-' && *c != '_').collect();
                    self.open_new_instance(Mode::from_key(&key));
                } else {
                    return ApiResponse::err(400, "body must contain mode, id or close");
                }
                ApiResponse::json(200, self.debug_state_json())
            }
            ("POST", ["api", "debug", "size"]) => {
                let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                let w = v["width"].as_f64().unwrap_or(1120.0) as f32;
                let h = v["height"].as_f64().unwrap_or(620.0) as f32;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                ApiResponse::json(200, json!({ "width": w, "height": h }))
            }
            _ => ApiResponse::err(404, format!("no route for {method} {path}")),
        }
    }

    // ---- MCP ---------------------------------------------------------------------------------

    fn handle_mcp(&mut self, body: &str, ctx: &egui::Context) -> ApiResponse {
        let Ok(req) = serde_json::from_str::<Value>(body) else {
            return ApiResponse::json(400, json!({
                "jsonrpc": "2.0", "id": Value::Null,
                "error": { "code": -32700, "message": "parse error" }
            }));
        };
        let Some(method) = req["method"].as_str() else {
            return ApiResponse::json(400, json!({
                "jsonrpc": "2.0", "id": req.get("id").cloned().unwrap_or(Value::Null),
                "error": { "code": -32600, "message": "invalid request" }
            }));
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);

        let result: Result<Value, (i64, String)> = match method {
            "initialize" => {
                let proto = req["params"]["protocolVersion"].as_str().unwrap_or("2024-11-05");
                Ok(json!({
                    "protocolVersion": proto,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": APP_ID, "version": model::APP_VERSION },
                    "instructions": "Control Scrcpy Studio: list devices/instances, create and start scrcpy sessions (mirror, virtual display, camera, app, recording, OTG), read logs, create desktop shortcuts, manage the scrcpy core."
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": mcp_tools() })),
            "tools/call" => {
                let name = req["params"]["name"].as_str().unwrap_or("");
                let args = req["params"].get("arguments").cloned().unwrap_or(json!({}));
                match self.mcp_tool(name, &args, ctx) {
                    Ok(v) => Ok(json!({
                        "content": [ { "type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default() } ],
                        "isError": false
                    })),
                    Err(e) => Ok(json!({
                        "content": [ { "type": "text", "text": e } ],
                        "isError": true
                    })),
                }
            }
            other => Err((-32601, format!("method not found: {other}"))),
        };

        match result {
            Ok(r) => ApiResponse::json(200, json!({ "jsonrpc": "2.0", "id": id, "result": r })),
            Err((code, msg)) => ApiResponse::json(200, json!({
                "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg }
            })),
        }
    }

    fn mcp_tool(&mut self, name: &str, args: &Value, ctx: &egui::Context) -> Result<Value, String> {
        match name {
            "studio_status" => Ok(self.status_json()),
            "studio_list_devices" => Ok(json!({
                "adb": self.adb.as_ref().map(|p| p.to_string_lossy().to_string()),
                "devices": self.devices.iter().map(|d| json!({
                    "serial": d.serial, "state": d.state, "model": d.model,
                    "transport": d.transport, "ready": d.is_ready()
                })).collect::<Vec<_>>()
            })),
            "studio_device_info" => {
                let serial = arg_str(args, "serial")?;
                if let Some((info, _)) = self.device_info.get(&serial) {
                    Ok(json!({
                        "serial": serial, "model": info.model, "android": info.android, "sdk": info.sdk,
                        "size": info.size, "density": info.density, "battery": info.battery
                    }))
                } else {
                    self.request_device_info(&serial, ctx);
                    Ok(json!({ "serial": serial, "status": "loading", "hint": "call again in a second" }))
                }
            }
            "studio_list_instances" => Ok(json!({
                "instances": self.data.instances.iter().map(|c| self.instance_json(c)).collect::<Vec<_>>()
            })),
            "studio_create_instance" => {
                let cfg = self.cfg_from_json(args)?;
                let id = cfg.id.clone();
                self.data.instances.push(cfg.clone());
                self.touch();
                self.save_now();
                Ok(json!({ "id": id, "instance": self.instance_json(&cfg) }))
            }
            "studio_update_instance" => {
                let id = arg_str(args, "id")?;
                let old = self.find_instance(&id).ok_or_else(|| format!("instance '{id}' not found"))?;
                if self.running.contains_key(&id) {
                    return Err("stop the instance before updating it".into());
                }
                let mut merged = serde_json::to_value(&old).map_err(|e| e.to_string())?;
                if let (Some(dst), Some(src)) = (merged.as_object_mut(), args.as_object()) {
                    for (k, v) in src {
                        if k != "id" {
                            dst.insert(k.clone(), v.clone());
                        }
                    }
                }
                let mut cfg = self.cfg_from_json(&merged)?;
                cfg.id = id.clone();
                cfg.opts.extend(old.opts.clone());
                cfg.shortcut_path = old.shortcut_path.clone();
                if let Some(pos) = self.data.instances.iter().position(|c| c.id == id) {
                    self.data.instances[pos] = cfg.clone();
                }
                self.touch();
                self.save_now();
                Ok(json!({ "id": id, "instance": self.instance_json(&cfg) }))
            }
            "studio_start_instance" => {
                let id = arg_str(args, "id")?;
                self.launch_instance(&id, ctx);
                Ok(json!({
                    "id": id,
                    "running": self.running.contains_key(&id),
                    "error": self.exits.get(&id).and_then(|e| e.err.clone())
                }))
            }
            "studio_stop_instance" => {
                let id = arg_str(args, "id")?;
                self.stop_instance(&id);
                Ok(json!({ "id": id, "stopping": true }))
            }
            "studio_restart_instance" => {
                let id = arg_str(args, "id")?;
                self.restart_instance(&id, ctx);
                Ok(json!({ "id": id, "restarting": true }))
            }
            "studio_duplicate_instance" => {
                let id = arg_str(args, "id")?;
                self.duplicate_instance(&id);
                Ok(json!({ "instances": self.data.instances.len() }))
            }
            "studio_delete_instance" => {
                let id = arg_str(args, "id")?;
                self.delete_instance(&id);
                Ok(json!({ "deleted": id }))
            }
            "studio_instance_logs" => {
                let id = arg_str(args, "id")?;
                let tail = args["tail"].as_u64().unwrap_or(200) as usize;
                let lines = self
                    .logs
                    .get(&id)
                    .and_then(|b| b.lock().ok().map(|g| {
                        let start = g.len().saturating_sub(tail.min(4000));
                        g[start..].to_vec()
                    }))
                    .unwrap_or_default();
                Ok(json!({ "id": id, "lines": lines }))
            }
            "studio_create_shortcut" => {
                let id = arg_str(args, "id")?;
                let start_menu = matches!(args["target"].as_str(), Some("start_menu") | Some("start-menu"));
                self.create_shortcut(&id, start_menu);
                let link = self.find_instance(&id).map(|c| c.shortcut_path).unwrap_or_default();
                if link.is_empty() {
                    Err("shortcut was not created (see app toast for the PowerShell error)".into())
                } else {
                    Ok(json!({ "id": id, "shortcut": link }))
                }
            }
            "studio_list_apps" => {
                let serial = arg_str(args, "serial")?;
                let refresh = args["refresh"].as_bool().unwrap_or(false);
                self.load_apps(&serial, refresh, ctx);
                let cache = self.apps.get(&serial);
                Ok(json!({
                    "serial": serial,
                    "loading": cache.map(|c| c.loading).unwrap_or(true),
                    "error": cache.and_then(|c| c.error.clone()),
                    "apps": cache.map(|c| c.apps.iter().map(|a| json!({"package": a.package, "label": a.label})).collect::<Vec<_>>()).unwrap_or_default()
                }))
            }
            "studio_launch_app" => {
                let serial = arg_str(args, "serial")?;
                let package = arg_str(args, "package")?;
                let new_display = args["new_display"].as_bool().unwrap_or(false);
                let label = args["label"].as_str().unwrap_or(&package).to_string();
                self.quick_launch_app(&serial, &package, &label, new_display, ctx);
                Ok(json!({ "serial": serial, "package": package, "new_display": new_display, "running": self.running.len() }))
            }
            "studio_screenshot" => {
                let path = crate::app::shot_path(args["path"].as_str().map(|s| s.to_string()));
                self.request_screenshot(Some(path.to_string_lossy().to_string()), ctx, None);
                Ok(json!({
                    "path": path.to_string_lossy(),
                    "status": "pending",
                    "hint": "the PNG is written on the next frame (~200-600ms); read the file after that"
                }))
            }
            "studio_debug_ui" => match args["action"].as_str().unwrap_or("state") {
                "state" => Ok(self.debug_state_json()),
                "tab" => {
                    self.set_tab(args["value"].as_str().unwrap_or(""));
                    Ok(self.debug_state_json())
                }
                "scroll" => {
                    let target = args["target"].as_str().unwrap_or("main").to_string();
                    let offset = args["offset"].as_f64().unwrap_or(0.0) as f32;
                    self.pending_scroll = Some((target.clone(), offset.max(0.0)));
                    Ok(json!({ "target": target, "offset": offset }))
                }
                "editor" => {
                    if args["close"].as_bool().unwrap_or(false) {
                        self.ui.editor = None;
                    } else if let Some(id) = args["id"].as_str() {
                        self.open_edit_instance(id);
                    } else if let Some(mode) = args["mode"].as_str() {
                        let key: String = mode.chars().filter(|c| *c != '-' && *c != '_').collect();
                        self.open_new_instance(Mode::from_key(&key));
                    } else {
                        return Err("provide mode, id or close=true".into());
                    }
                    Ok(self.debug_state_json())
                }
                "size" => {
                    let w = args["width"].as_f64().unwrap_or(1120.0) as f32;
                    let h = args["height"].as_f64().unwrap_or(620.0) as f32;
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                    Ok(json!({ "width": w, "height": h }))
                }
                other => Err(format!("unknown action '{other}' (state|tab|scroll|editor|size)")),
            },
            "studio_core_status" => Ok(json!({
                "active": self.active_core().map(|c| json!({
                    "version": c.version, "exe": c.exe.to_string_lossy(), "source": format!("{:?}", c.source)
                })),
                "cores": self.cores.iter().map(|c| json!({
                    "version": c.version, "exe": c.exe.to_string_lossy(), "active": self.active_core().map(|a| a.exe == c.exe).unwrap_or(false)
                })).collect::<Vec<_>>(),
                "latest": self.update.as_ref().map(|u| json!({ "version": u.version, "size": u.size, "asset": u.asset_name })),
                "download": self.dl.as_ref().map(|d| json!({ "version": d.version, "phase": d.phase, "done": d.done, "total": d.total })),
            })),
            "studio_download_core" => {
                if self.dl.is_some() {
                    return Err("a download is already running".into());
                }
                self.check_update(ctx);
                Ok(json!({ "status": "checking", "hint": "call studio_core_status until latest is available, then call again" }))
            }
            "studio_set_active_core" => {
                let path = arg_str(args, "path")?;
                if !Path::new(&path).exists() {
                    return Err(format!("path does not exist: {path}"));
                }
                self.select_core(path.clone(), ctx);
                Ok(json!({ "active": path }))
            }
            "studio_connect_device" => {
                let address = arg_str(args, "address")?;
                let Some(adb) = self.adb.clone() else { return Err("adb not found".into()) };
                let msg = crate::adb::connect(&adb, &address)?;
                Ok(json!({ "address": address, "output": msg }))
            }
            "studio_pair_device" => {
                let address = arg_str(args, "address")?;
                let code = arg_str(args, "code")?;
                let Some(adb) = self.adb.clone() else { return Err("adb not found".into()) };
                let msg = crate::adb::pair(&adb, &address, &code)?;
                Ok(json!({ "address": address, "output": msg }))
            }
            "studio_list_displays" => {
                let serial = arg_str(args, "serial")?;
                let Some(core) = self.active_core().cloned() else { return Err("no scrcpy core".into()) };
                let out = run_scrcpy(&core.exe, &["--list-displays", "-s", &serial], &core.dir())?;
                Ok(json!({ "serial": serial, "output": out }))
            }
            "studio_list_cameras" => {
                let serial = arg_str(args, "serial")?;
                let Some(core) = self.active_core().cloned() else { return Err("no scrcpy core".into()) };
                let out = run_scrcpy(&core.exe, &["--list-cameras", "-s", &serial], &core.dir())?;
                Ok(json!({ "serial": serial, "output": out }))
            }
            other => Err(format!("unknown tool '{other}'")),
        }
    }

    /// Config snippet used by the Settings tab.
    pub fn mcp_config_json(&self) -> String {
        let bridge = self
            .bridge_path
            .clone()
            .or_else(install_bridge)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "scrcpy-studio.mjs".into());
        let port = self.api.as_ref().map(|a| a.port).unwrap_or(0);
        json!({
            "mcp": {
                "scrcpy-studio": {
                    "type": "local",
                    "command": ["node", bridge],
                    "enabled": true
                }
            },
            "http_endpoint": if port > 0 { json!(format!("http://127.0.0.1:{port}/mcp")) } else { Value::Null },
            "token_file": api_file().to_string_lossy(),
        })
        .to_string()
    }
}

fn arg_str(args: &Value, key: &str) -> Result<String, String> {
    args[key]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing argument '{key}'"))
}

fn run_scrcpy(exe: &Path, args: &[&str], cwd: &Path) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    cmd.creation_flags(0x08000000);
    let out = cmd.output().map_err(|e| format!("run scrcpy: {e}"))?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    if !out.status.success() && text.trim().is_empty() {
        return Err(format!("scrcpy exited with {:?}", out.status.code()));
    }
    Ok(text.trim().to_string())
}

/// JSON tool schemas advertised through MCP `tools/list`.
fn mcp_tools() -> Vec<Value> {
    let obj = |props: Value, required: Value| json!({ "type": "object", "properties": props, "required": required });
    vec![
        tool("studio_status", "App, core, adb, device, instance and download status.", obj(json!({}), json!([]))),
        tool("studio_list_devices", "List connected Android devices (adb).", obj(json!({}), json!([]))),
        tool(
            "studio_device_info",
            "Model, Android version, resolution, density and battery for one device.",
            obj(json!({ "serial": { "type": "string" } }), json!(["serial"])),
        ),
        tool("studio_list_instances", "List configured scrcpy instances with running/exit state and command line.", obj(json!({}), json!([]))),
        tool(
            "studio_create_instance",
            "Create an instance. mode: mirror | new-display | camera | app | record | otg. options maps scrcpy flags (without --) to string/number/boolean; empty string means the bare flag.",
            obj(
                json!({
                    "name": { "type": "string" },
                    "mode": { "type": "string" },
                    "device": { "type": "string", "description": "adb serial; empty = auto-pick first ready device" },
                    "app_package": { "type": "string" },
                    "force_stop": { "type": "boolean" },
                    "options": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean", "null"] } },
                    "extra_args": { "type": "string" },
                    "record": { "type": "boolean" },
                    "record_path": { "type": "string" },
                    "auto_start": { "type": "boolean" }
                }),
                json!([]),
            ),
        ),
        tool(
            "studio_update_instance",
            "Update fields of an existing instance (same fields as create, plus id). Instance must be stopped.",
            obj(json!({ "id": { "type": "string" }, "name": { "type": "string" }, "options": { "type": "object" } }), json!(["id"])),
        ),
        tool("studio_start_instance", "Start an instance (spawns scrcpy).", obj(json!({ "id": { "type": "string" } }), json!(["id"]))),
        tool("studio_stop_instance", "Stop a running instance.", obj(json!({ "id": { "type": "string" } }), json!(["id"]))),
        tool("studio_restart_instance", "Stop then start an instance.", obj(json!({ "id": { "type": "string" } }), json!(["id"]))),
        tool("studio_duplicate_instance", "Duplicate an instance configuration.", obj(json!({ "id": { "type": "string" } }), json!(["id"]))),
        tool("studio_delete_instance", "Delete an instance (stops it first).", obj(json!({ "id": { "type": "string" } }), json!(["id"]))),
        tool(
            "studio_instance_logs",
            "Recent stdout/stderr lines of an instance.",
            obj(json!({ "id": { "type": "string" }, "tail": { "type": "number" } }), json!(["id"])),
        ),
        tool(
            "studio_create_shortcut",
            "Create a Windows shortcut that starts this instance. target: desktop (default) or start_menu.",
            obj(json!({ "id": { "type": "string" }, "target": { "type": "string" } }), json!(["id"])),
        ),
        tool(
            "studio_list_apps",
            "Installed launchable apps (package + label) for a device. First call starts loading; call again to read the list.",
            obj(json!({ "serial": { "type": "string" }, "refresh": { "type": "boolean" } }), json!(["serial"])),
        ),
        tool(
            "studio_launch_app",
            "Start an app on a device: normal mirror session or inside a new virtual display.",
            obj(
                json!({
                    "serial": { "type": "string" },
                    "package": { "type": "string" },
                    "label": { "type": "string" },
                    "new_display": { "type": "boolean" }
                }),
                json!(["serial", "package"]),
            ),
        ),
        tool("studio_core_status", "Installed scrcpy cores, latest GitHub release and download progress.", obj(json!({}), json!([]))),        tool("studio_download_core", "Check for (and install) the latest scrcpy core from GitHub.", obj(json!({}), json!([]))),
        tool("studio_set_active_core", "Switch to another scrcpy.exe on disk.", obj(json!({ "path": { "type": "string" } }), json!(["path"]))),
        tool("studio_connect_device", "adb connect to ip[:port] (wireless debugging).", obj(json!({ "address": { "type": "string" } }), json!(["address"]))),
        tool(
            "studio_pair_device",
            "adb pair with a 6-digit code (Android 11+ wireless debugging).",
            obj(json!({ "address": { "type": "string" }, "code": { "type": "string" } }), json!(["address", "code"])),
        ),
        tool("studio_list_displays", "List Android display ids on a device (`scrcpy --list-displays`).", obj(json!({ "serial": { "type": "string" } }), json!(["serial"]))),
        tool("studio_list_cameras", "List cameras on a device (`scrcpy --list-cameras`).", obj(json!({ "serial": { "type": "string" } }), json!(["serial"]))),
        tool(
            "studio_screenshot",
            "Capture Scrcpy Studio's own window to a PNG (no OS screen capture, no focus steal). Returns the path; the file is written on the next frame.",
            obj(json!({ "path": { "type": "string", "description": "absolute path or name under %APPDATA%\\ScrcpyStudio\\shots" } }), json!([])),
        ),
        tool(
            "studio_debug_ui",
            "Drive the UI in the background: action=state|tab|scroll|editor|size. No mouse or keyboard input is used.",
            obj(
                json!({
                    "action": { "type": "string" },
                    "value": { "type": "string", "description": "tab name for action=tab" },
                    "target": { "type": "string", "description": "scroll area: devices|instances|apps|core|settings|editor|main" },
                    "offset": { "type": "number" },
                    "mode": { "type": "string", "description": "editor: mirror|new-display|camera|app|record|otg" },
                    "id": { "type": "string" },
                    "close": { "type": "boolean" },
                    "width": { "type": "number" },
                    "height": { "type": "number" }
                }),
                json!(["action"]),
            ),
        ),
    ]
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({ "name": name, "description": description, "inputSchema": input_schema })
}
