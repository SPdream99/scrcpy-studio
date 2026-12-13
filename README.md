<p align="center">
  <img src="assets/icon_256.png" width="96" alt="Scrcpy Studio icon" />
</p>

<h1 align="center">Scrcpy Studio</h1>

<p align="center">
  <em>A native Windows GUI for <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> — many phones, many sessions, virtual displays, app launching, desktop shortcuts, and a built-in MCP server.</em>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/SPdream99/scrcpy-studio?display_name=release&sort=semver" /></a>
  <img alt="Downloads" src="https://img.shields.io/github/downloads/SPdream99/scrcpy-studio/total" />
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?logo=windows" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-native-000?logo=rust" />
  <img alt="MCP" src="https://img.shields.io/badge/MCP-stdio%20%2B%20HTTP-6E56CF" />
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green" />
</p>

<p align="center">
  <img src="docs/screenshots/instances.png" alt="Scrcpy Studio instances" width="920" />
</p>

Scrcpy Studio is a single portable `.exe` that turns the scrcpy command line into a manageable desktop app. It does **not** bundle scrcpy: the app downloads the official core (with adb and the required DLLs) from GitHub on demand, then reads **every option of that exact core** from `scrcpy --help`. The result keeps working across scrcpy releases and exposes new flags automatically.

Each phone session is a first-class object with its own mode, arguments, log, uptime and exit reason. Start a mirror on one phone, a virtual display on another and a recording on a third — all in parallel, all from one window.

> UI screenshots are captured by the app itself; feature pages use `--demo` simulated phones, while the live-session section shows a real Android emulator. No personal device data is shown.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/devices.png" alt="Devices" /></td>
    <td width="50%"><img src="docs/screenshots/apps.png" alt="Apps" /></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Devices</b> — USB/Wi-Fi, device info, mirror / virtual display / camera / record / apps actions</sub></td>
    <td align="center"><sub><b>Apps</b> — launchable apps read from the phone, with search and recent apps</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/screenshots/editor.png" alt="New instance" width="920" />
</p>
<p align="center"><sub><b>New instance</b> — mode cards, device picker and options generated from the active scrcpy core</sub></p>

### Verified with a live Android session

<table>
  <tr>
    <td width="55%"><img src="docs/screenshots/instances_live.png" alt="Running session" /></td>
    <td width="45%"><img src="docs/screenshots/live_mirror.png" alt="scrcpy mirror window" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Release v1.0.1 running a session against an Android 7.1.1 emulator (scrcpy 5.1)</sub></td>
    <td align="center"><sub>The mirrored device opened by the app — no mock-up</sub></td>
  </tr>
</table>

The right-hand window is the actual scrcpy session launched by Scrcpy Studio. The log panel for that
instance reported `ADB device found`, `Video decoding: d3d11va` and `Texture (D3D11VA): 1088x1920`.

## Features

| Area | What you get |
|---|---|
| **Devices** | USB and Wi‑Fi (`adb devices -l`), model/Android/resolution/battery, wireless pairing (Android 11+), enable TCP/IP, mirror all |
| **Instances** | Any number of parallel scrcpy processes; start / stop / restart / duplicate / delete; live logs and exit reasons |
| **Modes** | Mirror, **virtual display** (`--new-display=WxH/dpi`), Camera, Start app, Record only, OTG |
| **Virtual displays** | Independent extra screens with resolution/DPI presets, flex display, IME policy — several at once |
| **Apps** | Read launchable apps (`--list-apps`), search, open in a normal session or a new virtual display |
| **Recording** | Per-instance file, format (mp4/mkv/opus…), time limit, automatic path under `Videos\Scrcpy Studio` |
| **Core manager** | Detect installed cores (PATH/winget), download the latest official win64 build, SHA-256 check, switch cores |
| **Options** | Curated main options per mode **plus** every advanced option parsed from the active core, with typed widgets |
| **Shortcuts** | Desktop / Start menu `.lnk` that starts one specific instance |
| **MCP / HTTP API** | Local authenticated endpoint: instances, devices, apps, logs, shortcuts, core, screenshots, background UI control |
| **Self-screenshot** | The app captures its own framebuffer to PNG — no OS screen capture, no focus stealing |
| **UI** | Dark native interface, Vietnamese and English, single portable executable |

## Requirements

- Windows 10/11 **x64**.
- A phone with **USB debugging** enabled (or wireless debugging on Android 11+).
- Internet access the first time you download the scrcpy core.
- Optional: **Node.js 14+** only for the MCP stdio bridge.

## Install

### Portable build

1. Download `ScrcpyStudio_vX.Y.Z_Win64.zip` from [Releases](../../releases/latest).
2. Extract anywhere and run `ScrcpyStudio.exe` — no installer, no runtime, no WebView.
3. Open **scrcpy core → Download latest**. The official release is unpacked to
   `%LOCALAPPDATA%\ScrcpyStudio\core\` and the bundled adb is used automatically.
4. Plug in the phone, accept the USB-debugging prompt, then open **Devices → Mirror**.

> The executable is unsigned, so Windows SmartScreen may ask for confirmation on first launch.

### Portability

| Check | Result |
|---|---|
| PE imports | Windows system DLLs only (`KERNEL32`, `USER32`, `GDI32`, `OPENGL32`, `dwmapi`, UCRT `api-ms-win-crt-*`); no MSYS2/MinGW runtime DLLs |
| Copied to another folder, `PATH` reduced to Windows directories | starts, API and UI work |
| Fresh `%APPDATA%` / `%LOCALAPPDATA%` (no state, no core) | starts with the first-run core screen |
| Real device | Release v1.0.1 mirrored an Android 7.1.1 x86_64 emulator with official scrcpy 5.1 |

Windows 10 or newer is required because the build uses the Universal C Runtime (`ucrtbase.dll`).

### Try the UI without a phone

```powershell
ScrcpyStudio.exe --demo
```

Demo mode fills the UI with simulated phones, apps and sessions. Nothing is written to `state.json`.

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

`build.ps1` adds `%MSYS2_ROOT%\ucrt64\bin` to `PATH` (default `C:\msys64`). The icon, DPI-aware manifest and VERSIONINFO are compiled from `res\` by `build.rs`.

Tests (option parser against a real scrcpy 5.x help fixture, argv builder, adb parsers):

```powershell
.\build.ps1 test --lib
```

## Quick start

1. **Core** — download the latest scrcpy build once.
2. **Devices** — pick a phone, then choose an action: *Mirror*, *Virtual display*, *Camera*, *Record* or *Apps*.
3. **Instances** — every action creates an instance; edit it to change options, watch its log, duplicate it or create a shortcut.
4. **MCP** *(optional)* — connect an agent through the stdio bridge or HTTP API.

## Modes

| Mode | What it runs | Notes |
|---|---|---|
| Mirror | `scrcpy` | Normal phone screen in a window |
| Virtual display | `scrcpy --new-display=1600x900/240 …` | Extra display; the main phone screen stays untouched |
| Camera | `scrcpy --video-source=camera …` | Android 12+; camera id/facing/size/fps/torch/zoom |
| Start app | `scrcpy --start-app=<package>` | Optional force-stop (`+package`) and new virtual display |
| Record only | `scrcpy --no-playback --record=…` | No PC window; file recording |
| OTG | `scrcpy --otg` | Keyboard/mouse over the cable without adb mirroring |

Every instance can also set audio, codec/bitrate/FPS, keyboard/mouse/gamepad mode, window geometry, screen-off/stay-awake, tunnel host/port, recording and any advanced flag.

### How full option coverage works

At startup the app runs the active core's `scrcpy --help` and parses it. The editor renders:

- a curated **Main options** section per mode (friendly labels, enums, paths, virtual-display presets);
- an **Advanced** section containing *every* option that core reports, searchable, with typed widgets and the core's own help text.

Options unknown to an older core are skipped with a warning instead of being passed blindly. New flags added by a future scrcpy appear automatically in Advanced.

## Multiple devices and sessions

Each instance is an independent `scrcpy.exe` process with its own arguments, log file and lifecycle. There is no shared pool and no hidden limit.

- **Start all / Stop all** from the Instances header.
- **Duplicate** copies an instance configuration (second phone, second display, second recording).
- Logs stream live and are written to `%APPDATA%\ScrcpyStudio\logs\`.
- A shortcut launches the app with `--instance <id>`; if the app is already running, the command is forwarded to that window (single instance).

## MCP server and HTTP API

The app exposes an authenticated JSON-RPC endpoint on loopback only:

- `POST http://127.0.0.1:<port>/mcp` — MCP (`initialize`, `tools/list`, `tools/call`)
- `GET  http://127.0.0.1:<port>/api/status` — plain REST (instances, devices, cores, apps, logs)
- Token: `%APPDATA%\ScrcpyStudio\api.json`, rotated on every launch; **Settings → MCP** can copy it.
- MCP can be disabled entirely in Settings.

### Connect an MCP client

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

The bridge reads `api.json` and forwards each JSON-RPC line. The app must be running; when MCP is switched off it returns a clear "disabled in Settings" error.

<details>
<summary><strong>All MCP tools (24)</strong></summary>

**Status & devices** — `studio_status`, `studio_list_devices`, `studio_device_info`, `studio_connect_device`, `studio_pair_device`

**Instances** — `studio_list_instances`, `studio_create_instance`, `studio_update_instance`, `studio_start_instance`, `studio_stop_instance`, `studio_restart_instance`, `studio_duplicate_instance`, `studio_delete_instance`, `studio_instance_logs`

**Apps, displays, cameras** — `studio_list_apps`, `studio_launch_app`, `studio_list_displays`, `studio_list_cameras`

**Core** — `studio_core_status`, `studio_download_core`, `studio_set_active_core`

**Shortcuts & UI** — `studio_create_shortcut`, `studio_screenshot`, `studio_debug_ui`

</details>

Example from PowerShell:

```powershell
$api = Get-Content "$env:APPDATA\ScrcpyStudio\api.json" -Raw | ConvertFrom-Json
$h = @{ Authorization = "Bearer $($api.token)" }
Invoke-RestMethod "http://127.0.0.1:$($api.port)/api/status" -Headers $h
```

### Debug API and background control

The app can capture **its own window framebuffer** and be driven without any mouse or keyboard input:

| Endpoint | Purpose |
|---|---|
| `POST /api/debug/screenshot {"path":"shot.png"}` | Save a PNG of the app window (next frame) |
| `POST /api/debug/tab {"tab":"settings"}` | Switch page |
| `POST /api/debug/scroll {"target":"settings","offset":1500}` | Scroll a page/editor |
| `POST /api/debug/editor {"mode":"new-display"}` / `{"id":"…"}` / `{"close":true}` | Open or close the editor |
| `POST /api/debug/size {"width":1400,"height":1000}` | Resize for full-page captures |
| `GET /api/debug/state` | Current tab, editor and window size |

CLI equivalents that never activate the window:

```powershell
ScrcpyStudio.exe --background --tab settings
ScrcpyStudio.exe --background --demo --new mirror
ScrcpyStudio.exe --background --edit <instance-id>
```

## Architecture

```mermaid
flowchart LR
    subgraph PC[Windows PC]
        UI[Scrcpy Studio GUI]
        API[Loopback API / MCP]
        CORE[Core manager]
        PROC[Process supervisor]
    end
    AGENT[MCP client / agent] -->|stdio bridge| API
    API <--> UI
    UI --> PROC
    PROC -->|spawn| SCRCPY[scrcpy.exe]
    SCRCPY -->|adb| PHONE[Android phone]
    CORE -->|download + verify| GH[GitHub releases]
    CORE --> SCRCPY
```

| File | Responsibility |
|---|---|
| `src/main.rs` | window, CLI flags, dark title bar, embedded icon, panic log |
| `src/app.rs` | state, event loop, sidebar shell, instances, screenshots, demo data |
| `src/model.rs` | instance/settings model, paths |
| `src/options.rs` | `scrcpy --help` parser, option catalog, argv builder, warnings |
| `src/core.rs` | core discovery, GitHub release, download/extract/SHA-256 |
| `src/adb.rs` | devices, props, wireless pair/connect, app list |
| `src/proc.rs` | hidden process spawn, log pipes, supervisor |
| `src/api.rs` | loopback HTTP + MCP JSON-RPC, REST and debug routes |
| `src/shortcut.rs` | `.lnk` creation via WScript.Shell |
| `src/ui/*` | egui pages: devices, instances, apps, core, settings, editor, logs |
| `mcp/scrcpy-studio.mjs` | stdio MCP bridge (Node, no dependencies) |

## Data and privacy

| Path | Contents |
|---|---|
| `%APPDATA%\ScrcpyStudio\state.json` | settings, instances, recent apps |
| `%APPDATA%\ScrcpyStudio\api.json` | local API/MCP port and rotating token |
| `%APPDATA%\ScrcpyStudio\mcp\scrcpy-studio.mjs` | stdio bridge copy |
| `%APPDATA%\ScrcpyStudio\logs\*.log` | per-run scrcpy logs |
| `%APPDATA%\ScrcpyStudio\shots\*.png` | self-captured screenshots |
| `%LOCALAPPDATA%\ScrcpyStudio\core\` | downloaded scrcpy cores |

No telemetry. The only outbound connection is the scrcpy release download from GitHub. The API listens on `127.0.0.1` only and requires the token.

## CLI

| Flag | Meaning |
|---|---|
| `--instance <id>` | Start one instance (used by shortcuts); forwarded to a running app |
| `--edit <id>` | Open an instance in the editor |
| `--new <mode>` | Open a new instance in `mirror`, `new-display`, `camera`, `app`, `record` or `otg` |
| `--tab <name>` | Start on `devices`, `instances`, `apps`, `core` or `settings` |
| `--background` | Show the window without activating it (automation, screenshots) |
| `--demo` | Load simulated phones/apps/sessions; never persisted |

## Limitations and roadmap

- Windows x64 only (the MCP bridge itself is portable).
- One app instance at a time (IPC forwards `--instance` launches to the running window).
- No tray icon yet; closing the app can stop all sessions or keep them running.
- Camera mode and virtual displays depend on the phone/Android version; core errors surface in the log panel.
- MCP/HTTP are loopback-only and token-protected; do not expose the port.
- Planned: tray mode, ARM64 build, presets, automatic app updates, CI-built releases.

## Credits

- [scrcpy](https://github.com/Genymobile/scrcpy) by Genymobile — the engine; downloaded at runtime, not bundled (Apache-2.0).
- [egui / eframe](https://github.com/emilk/egui) — immediate-mode GUI.
- Android platform tools (`adb`) ship inside the official scrcpy release.
- The help-text fixture in `src/fixtures` is from scrcpy (Apache-2.0).
- UI fonts are the system Segoe UI / Consolas.

## License

MIT — see [LICENSE](LICENSE). scrcpy remains under its own Apache-2.0 license and is fetched separately.
