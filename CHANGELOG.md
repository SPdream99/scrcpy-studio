# Changelog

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
