# Scrcpy Studio — design notes

Native Windows GUI (Rust + eframe/egui, glow) that manages the official `scrcpy.exe` (NOT bundled).
Product: multi-device, multi-instance scrcpy manager with virtual displays, app launch, desktop shortcuts.

## Hard constraints
- Toolchain: Rust GNU target (`x86_64-pc-windows-gnu`) + MSYS2 UCRT64 gcc/ar (PATH set by `build.ps1`).
- egui/eframe 0.31. Do not use APIs renamed in later versions. Avoid `Frame::none`, `Rounding`, `menu::bar`.
- No webview/electron. No extra crates beyond Cargo.toml.
- Windows paths, no shell pipelines in Rust code; use std::process::Command.
- All UI strings bilingual via `i18n::t(lang, "Tiếng Việt", "English")`.
- When spawning scrcpy/adb: hide console with `CREATE_NO_WINDOW` (0x08000000), read stdout+stderr.

## Runtime layout
- `%APPDATA%\ScrcpyStudio\state.json` — settings, instances, presets, recent apps.
- `%LOCALAPPDATA%\ScrcpyStudio\core\<scrcpy-win64-vX.Y>\scrcpy.exe` — downloaded cores.
- `%APPDATA%\ScrcpyStudio\logs\<instance>-<stamp>.log`.
- IPC: loopback TCP `127.0.0.1`, port stored in `%APPDATA%\ScrcpyStudio\ipc.port`.

## Modules
- `model.rs` — InstanceCfg (id, name, device serial, Mode, app_pkg, opts: BTreeMap<long-option,value>, extra_args, record fields), Settings, AppData, paths.
- `util.rs` — time/bytes/quoting/date stamp/id helpers.
- `persist.rs` — load/save state.json atomically.
- `i18n.rs` — `t(lang, vi, en)`.
- `options.rs` — parse `scrcpy --help` into HelpSpec; option metadata (widget kind, label VI/EN, mode bitmask); arg builder; unit tests.
- `core.rs` — core discovery (`--version`), GitHub latest release (ureq), download zip with progress + cancel, sha256 check, extract, install.
- `adb.rs` — `adb devices -l` parse, device info via getprop/wm size, connect/pair/tcpip, app list (`scrcpy --list-apps` then `adb shell pm list packages -3` fallback), tolerant parsers + tests.
- `proc.rs` — spawn scrcpy with pipes, reader threads, supervisor thread, stop flag, log file, ProcEvent channel.
- `shortcut.rs` — create `.lnk` via PowerShell WScript.Shell (no COM unsafe code).
- `ipc.rs` — single instance (second launch forwards `launch:<id>` to the running window).
- `app.rs` — AppState, event loop, methods (refresh_devices, load_apps, check_update, download_core, launch/stop), tab dispatch.
- `api.rs` — loopback HTTP + MCP JSON-RPC endpoint (bearer token from `api.json`), REST routes and 22 MCP tools; UI thread executes calls through a channel.
- `mcp/scrcpy-studio.mjs` — stdio MCP bridge (Node, no deps) that forwards JSON-RPC to `/mcp`; copied to `%APPDATA%\ScrcpyStudio\mcp\` at startup.
- `ui/*` — egui widgets per tab; only call AppState methods.

## Option engine
`HelpSpec { version, options: Vec<OptSpec { long, short, arg: ArgSpec(None|Required("value")|Optional("mode")), desc }> }`
parsed from the installed core's own `--help`, so every scrcpy version (2.x–5.x, future) is supported:
curated metadata only sets widget kind/labels; any new flag automatically appears in the Advanced section.
Builder order: `-s <serial>`, then options in help order, then `--new-display`/`--start-app`, record file, extra args.
Unknown-to-core options are skipped with a warning (never passed blindly to an older core).

## Modes
Mirror, Virtual display (`--new-display[=WxH/dpi]`), Camera (`--video-source=camera`), Start app (`--start-app=…`, optional `+` force-stop, optional new display), Record only (`--no-playback --record`), OTG.

## Verify
1. `cargo build --release` → PE32+ x86-64, icon/manifest/VERSIONINFO embedded.
2. Run exe, screenshot main window + editor, inspect.
3. Check/download latest core from GitHub, run `scrcpy --version` of downloaded core.
4. Launch instance with no device → error surfaced in log panel; with device → mirror window.
5. Create desktop shortcut, verify .lnk target/args; second launch forwards to single instance.

## Self-screenshot / background QA
- `ViewportCommand::Screenshot` → save `Event::Screenshot` PNG (`src/app.rs::poll_screenshots`); no OS capture, no focus change.
- `--background` starts the window with `with_active(false)` and skips first-frame activation commands.
- HTTP `POST /api/debug/{tab,scroll,editor,size,screenshot}` + MCP `studio_debug_ui` / `studio_screenshot` drive the UI without mouse/keyboard.
