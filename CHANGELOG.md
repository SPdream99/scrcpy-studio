# Changelog

## 1.0.1 — 2026-12-14

### Fixed

- Editor window could exceed the app viewport and clip the close button, mode cards and right-hand controls.
- Mode cards now use equal-width columns and reflow (3 → 2 → 1 columns) on narrow windows instead of overlapping.
- Devices detail column scrolls instead of cutting off device info/sessions.
- Panic messages are written to `%APPDATA%\ScrcpyStudio\panic.log` instead of disappearing in a release build.

### Added

- `--demo` starts the UI with simulated phones, apps and instances (never written to `state.json`) — useful for previews and screenshots.
- New self-captured screenshots in `docs/screenshots` and a rewritten README.

## 1.0.0 — 2026-12-14

First public release.

### Highlights

- Native Windows GUI for scrcpy (Rust + egui), portable single `.exe`, dark UI, Vietnamese/English.
- Multi-device, multi-instance manager: start/stop/restart/duplicate, live logs, exit reasons.
- Six session modes: mirror, virtual display (`--new-display`), camera, start app, record-only, OTG.
- Core manager: detects installed cores, downloads the latest official win64 build from GitHub, SHA-256 verification.
- Options are generated from the active core's `scrcpy --help`: curated basic set per mode + every advanced flag.
- App list per device; launch an app in a normal session or a new virtual display.
- Desktop/Start menu shortcuts that start one specific instance.
- Built-in MCP server (stdio bridge + loopback HTTP JSON-RPC) with 24 tools.
- Self-screenshot API and background UI control (`--background`, `/api/debug/*`) without stealing keyboard/mouse focus.
- Editable settings, JSON state, per-instance log files, no telemetry.
