<p align="center">
  <img src="assets/icon_256.png" width="88" alt="Scrcpy Studio icon" />
</p>

<h1 align="center">Scrcpy Studio</h1>

<p align="center">
  <em>A native Windows GUI for <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> — many phones, many sessions, virtual displays, app launching, desktop shortcuts, and an MCP server for agents.</em>
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?logo=windows" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-native-000?logo=rust" />
  <img alt="MCP" src="https://img.shields.io/badge/MCP-stdio%20%2B%20HTTP-6E56CF" />
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green" />
</p>

<p align="center">
  <img src="docs/screenshots/instances.png" alt="Scrcpy Studio — instances" width="900" />
</p>

Scrcpy Studio is a single portable `.exe` that turns the scrcpy CLI into a manageable desktop app. It does **not** bundle scrcpy: the app downloads the official core (plus adb and the required DLLs) from GitHub on demand, then discovers **every option of that exact core** from `scrcpy --help`, so it keeps working across scrcpy versions and future flags.

---

## Why

scrcpy is excellent, but its CLI becomes hard to juggle once you have two phones, three windows, a virtual display and a recording running at once. Scrcpy Studio keeps every session as a first-class object:

- one row per **instance** — mode, device, command line, log, uptime, exit code;
- start/stop/restart/duplicate without remembering flags;
- discover the app list on the phone and launch straight into a session;
- create a desktop shortcut that reproduces one instance with one double-click.

## Features

| Area | What you get |
|---|---|
| **Devices** | USB and Wi‑Fi (`adb devices -l`), device info, wireless pairing (Android 11+), enable TCP/IP, mirror-all |
| **Instances** | Any number of parallel scrcpy processes, start/stop/restart/duplicate/delete, per-instance logs, exit reasons |
| **Modes** | Mirror, **virtual display** (`--new-display=WxH/dpi`), Camera, Start app, Record only, OTG |
| **Virtual displays** | Independent extra screens with custom resolution/DPI, optional flex-display, per-display IME policy |
| **Apps** | Read launchable apps from the phone (`--list-apps`), search, launch inside a normal session or a new virtual display |
| **Recording** | Per-instance file, format (mp4/mkv/opus…), time limit, auto path under `Videos\Scrcpy Studio` |
| **Core manager** | Detect installed cores (PATH/winget), download the latest official win64 build, SHA-256 check, switch cores |
| **Options** | Curated basic options per mode **plus** the full option set parsed from the active core, with typed widgets |
| **Shortcuts** | Desktop / Start menu `.lnk` that starts one specific instance (`--instance <id>`) |
| **Multi-monitor workflow** | Windows are independent scrcpy windows; keep several phones and virtual displays open at once |
| **MCP / HTTP API** | Local authenticated endpoint to list/create/start/stop instances, read logs, take screenshots, drive the UI |
| **Self-screenshot** | The app captures its own framebuffer to PNG — no OS screen capture, no focus stealing |
| **Bilingual UI** | Vietnamese and English, switchable in Settings |

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/editor.png" alt="New instance wizard" /></td>
    <td width="50%"><img src="docs/screenshots/devices.png" alt="Devices empty state" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Mode tiles, device picker and core-driven options</sub></td>
    <td align="center"><sub>Devices page with a drawn empty state</sub></td>
  </tr>
</table>

Screenshots are produced by the app's own screenshot API (see [Debug API](#debug-api--background-control)).

## Requirements

- Windows 10/11 **x64**.
- A phone with **USB debugging** enabled (or wireless debugging on Android 11+).
- Internet access the first time you download the scrcpy core.
- Optional: **Node.js 14+** only if you want the MCP stdio bridge.

## Install

### Portable build (recommended)

1. Download `ScrcpyStudio_vX.Y.Z_Win64.zip` from [Releases](../../releases/latest).
2. Extract anywhere and run `ScrcpyStudio.exe` (no installer, no runtime).
3. Open **scrcpy core → Download latest**. The app unpacks the official release under
   `%LOCALAPPDATA%\ScrcpyStudio\core\` and uses the adb that ships with it.
4. Plug in the phone, accept the USB-debugging prompt, then open **Devices → Mirror**.

> The executable is unsigned, so Windows SmartScreen may ask for confirmation on first launch.

### Build from source

Prerequisites:

- Rust with the GNU target: `rustup toolchain install stable-x86_64-pc-windows-gnu`
- [MSYS2](https://www.msys2.org/) with `mingw-w64-ucrt-x86_64-gcc` (provides `gcc`, `ar`, `windres`)

```powershell
git clone https://github.com/SPdream99/scrcpy-studio.git
cd scrcpy-studio
.\build.ps1              # debug
.\build.ps1 build --release
# → target\x86_64-pc-windows-gnu\release\ScrcpyStudio.exe
```

`build.ps1` puts `%MSYS2_ROOT%\ucrt64\bin` on `PATH` (default `C:\msys64`). The app icon, DPI-aware manifest and VERSIONINFO are compiled from `res\` by `build.rs`.

Tests (argument builder, `scrcpy --help` parser against a real 5.x help fixture, adb parsers):

```powershell
.\build.ps1 test --lib
```

## Modes

| Mode | What it runs | Notes |
|---|---|---|
| Mirror | `scrcpy` | Normal phone screen in a window |
| Virtual display | `scrcpy --new-display=1600x900/240 …` | Extra display; main phone screen stays untouched |
| Camera | `scrcpy --video-source=camera …` | Android 12+; camera id/facing/size/fps/torch/zoom |
| Start app | `scrcpy --start-app=<package>` | Optional new virtual display and force-stop (`+package`) |
| Record only | `scrcpy --no-playback --record=…` | No PC window; file recording |
| OTG | `scrcpy --otg` | Keyboard/mouse over the cable without adb mirroring |

Every instance can additionally set audio, video codec/bitrate/FPS, keyboard/mouse/gamepad mode, window geometry, screen-off/stay-awake, tunnel host/port, recording, and any advanced flag.

### Full option coverage

At startup the app runs the active core's `scrcpy --help` and parses it. The editor renders:

- a curated **Main options** section per mode (friendly labels, enums, paths, virtual-display presets);
- an **Advanced** section containing *every* option that core reports, searchable, with typed widgets and the core's own help text.

Options unknown to an older core are skipped with a warning instead of being passed blindly. New flags added by a future scrcpy appear automatically in Advanced.

## Multiple devices, multiple instances

Each instance is an independent `scrcpy.exe` process with its own arguments, log file and lifecycle. There is no shared pool and no hidden limit: open a mirror for one phone, a virtual display for another, and a recording session on a third.

- **Start all / Stop all** in the Instances header.
- **Duplicate** copies an instance configuration (useful for a second phone or a second display).
- Logs stream live (stdout/stderr) and are also written to `%APPDATA%\ScrcpyStudio\logs\`.
- A shortcut created for an instance launches the app with `--instance <id>`; if the app is already running, the command is forwarded to that window (single instance).

## MCP server & HTTP API

The app exposes an authenticated JSON-RPC endpoint on loopback only:

- `POST http://127.0.0.1:<port>/mcp` — MCP (`initialize`, `tools/list`, `tools/call`)
- `GET  http://127.0.0.1:<port>/api/status` — plain REST (instances, devices, cores, apps, logs)
- Token: `%APPDATA%\ScrcpyStudio\api.json`, rotated on every launch; the Settings page can copy it.
- MCP can be disabled entirely in **Settings → MCP**.

### Connect from an MCP client

The repo ships a dependency-free stdio bridge; the app also writes a copy to
`%APPDATA%\ScrcpyStudio\mcp\scrcpy-studio.mjs`.

**OpenCode**

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "scrcpy-studio": {
      "type": "local",
      "command": ["node", "C:\\Users\\<you>\\AppData\\Roaming\\ScrcpyStudio\\mcp\\scrcpy-studio.mjs"],
      "enabled": true
    }
  }
}
```

**Claude Desktop**

```json
{
  "mcpServers": {
    "scrcpy-studio": {
      "command": "node",
      "args": ["C:\\Users\\<you>\\AppData\\Roaming\\ScrcpyStudio\\mcp\\scrcpy-studio.mjs"]
    }
  }
}
```

The bridge reads `api.json` and forwards each JSON-RPC line. The app must be running; when MCP is switched off the bridge returns a clear "disabled in Settings" error.

<details>
<summary><strong>MCP tools</strong></summary>

**Status & devices**
`studio_status`, `studio_list_devices`, `studio_device_info`, `studio_connect_device`, `studio_pair_device`

**Instances**
`studio_list_instances`, `studio_create_instance`, `studio_update_instance`, `studio_start_instance`, `studio_stop_instance`, `studio_restart_instance`, `studio_duplicate_instance`, `studio_delete_instance`, `studio_instance_logs`

**Apps, displays, cameras**
`studio_list_apps`, `studio_launch_app`, `studio_list_displays`, `studio_list_cameras`

**Core**
`studio_core_status`, `studio_download_core`, `studio_set_active_core`

**Shortcuts & UI**
`studio_create_shortcut`, `studio_screenshot`, `studio_debug_ui`

</details>

Example from PowerShell:

```powershell
$api = Get-Content "$env:APPDATA\ScrcpyStudio\api.json" -Raw | ConvertFrom-Json
$h = @{ Authorization = "Bearer $($api.token)" }
Invoke-RestMethod "http://127.0.0.1:$($api.port)/api/status" -Headers $h
```

### Debug API & background control

The app can capture **its own window framebuffer** and be driven without any mouse or keyboard input — handy for automation, tests and agents:

| Endpoint | Purpose |
|---|---|
| `POST /api/debug/screenshot {"path":"shot.png"}` | Save a PNG of the app window (next frame) |
| `POST /api/debug/tab {"tab":"settings"}` | Switch page |
| `POST /api/debug/scroll {"target":"settings","offset":1500}` | Scroll a page/editor |
| `POST /api/debug/editor {"mode":"new-display"}` / `{"id":"…"}` / `{"close":true}` | Open or close the editor |
| `POST /api/debug/size {"width":1400,"height":1000}` | Resize the window for full-page captures |
| `GET /api/debug/state` | Current tab, editor, window size |

CLI equivalents that never activate the window:

```powershell
ScrcpyStudio.exe --background --tab settings
ScrcpyStudio.exe --background --new mirror
ScrcpyStudio.exe --background --edit <instance-id>
```

## Data & privacy

| Path | Contents |
|---|---|
| `%APPDATA%\ScrcpyStudio\state.json` | settings, instances, recent apps |
| `%APPDATA%\ScrcpyStudio\api.json` | local API/MCP port and rotating token |
| `%APPDATA%\ScrcpyStudio\mcp\scrcpy-studio.mjs` | stdio bridge copy |
| `%APPDATA%\ScrcpyStudio\logs\*.log` | per-run scrcpy logs |
| `%APPDATA%\ScrcpyStudio\shots\*.png` | self-captured screenshots |
| `%LOCALAPPDATA%\ScrcpyStudio\core\` | downloaded scrcpy cores |

No telemetry, no outbound connections except the scrcpy release download from GitHub. The API listens on `127.0.0.1` only and requires the token.

## Architecture

| File | Responsibility |
|---|---|
| `src/main.rs` | window, CLI flags, dark title bar, embedded icon |
| `src/app.rs` | state, event loop, sidebar shell, instance lifecycle, screenshots |
| `src/model.rs` | instance/settings data model, paths |
| `src/options.rs` | `scrcpy --help` parser, option catalog, argv builder, warnings |
| `src/core.rs` | core discovery, GitHub release, download/extract/SHA-256 |
| `src/adb.rs` | devices, props, wireless pair/connect, app list |
| `src/proc.rs` | hidden process spawn, log pipes, supervisor |
| `src/api.rs` | loopback HTTP + MCP JSON-RPC, REST routes, debug endpoints |
| `src/shortcut.rs` | `.lnk` creation via WScript.Shell |
| `src/ui/*` | egui pages: devices, instances, apps, core, settings, editor, logs |
| `mcp/scrcpy-studio.mjs` | stdio MCP bridge (Node, no dependencies) |

## Limitations & roadmap

- Windows x64 only (the GUI uses Win32 conventions; the MCP bridge is cross-platform).
- One app instance at a time (an IPC channel forwards `--instance` launches to the running window).
- No tray icon yet; closing the app can stop all sessions or keep them running.
- Camera mode and virtual displays depend on the phone/Android version; the UI surfaces the core's errors in the log panel.
- MCP/HTTP are loopback-only and token-protected; do not expose the port.

## Credits

- [scrcpy](https://github.com/Genymobile/scrcpy) by Genymobile — the engine; downloaded at runtime, not bundled (Apache-2.0).
- [egui / eframe](https://github.com/emilk/egui) — immediate-mode GUI.
- Android platform tools (`adb`) ship inside the official scrcpy release.
- UI fonts are the system Segoe UI / Consolas.

## License

MIT — see [LICENSE](LICENSE). scrcpy itself remains under its own Apache-2.0 license and is fetched separately.
