use crate::model::{InstanceCfg, Lang, Mode};
use crate::util;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgSpec {
    None,
    Required(String),
    Optional(String),
}

#[derive(Clone, Debug)]
pub struct OptSpec {
    pub long: String,
    pub short: Option<char>,
    pub arg: ArgSpec,
    pub desc: String,
}

#[derive(Clone, Debug, Default)]
pub struct HelpSpec {
    pub version: String,
    pub options: Vec<OptSpec>,
}

impl HelpSpec {
    pub fn get(&self, long: &str) -> Option<&OptSpec> {
        self.options.iter().find(|o| o.long == long)
    }
    pub fn supports(&self, long: &str) -> bool {
        self.get(long).is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptKind {
    Flag,
    Text,
    Int,
    Float,
    Enum(&'static [&'static str]),
    Path,
    NewDisplay,
    Tcpip,
    Orientation,
}

#[derive(Clone, Copy, Debug)]
pub struct OptMeta {
    pub key: &'static str,
    pub kind: OptKind,
    /// Vietnamese label; "" -> auto from key
    pub vi: &'static str,
    /// English label; "" -> auto from key
    pub en: &'static str,
    /// modes where this option is shown in the Basic section (bitmask: 1 Mirror, 2 NewDisplay, 4 Camera, 8 App, 16 Record, 32 Otg)
    pub modes: u8,
    /// sort order inside Basic section
    pub order: u16,
}

pub const MODE_MIRROR: u8 = 1;
pub const MODE_ND: u8 = 2;
pub const MODE_CAMERA: u8 = 4;
pub const MODE_APP: u8 = 8;
pub const MODE_RECORD: u8 = 16;
pub const MODE_OTG: u8 = 32;

pub fn mode_bit(m: Mode) -> u8 {
    match m {
        Mode::Mirror => MODE_MIRROR,
        Mode::NewDisplay => MODE_ND,
        Mode::Camera => MODE_CAMERA,
        Mode::App => MODE_APP,
        Mode::RecordOnly => MODE_RECORD,
        Mode::Otg => MODE_OTG,
    }
}

const O_DEFAULT: u16 = 900;

pub static META: &[OptMeta] = &[
    // ---- session / device ----
    OptMeta { key: "serial", kind: OptKind::Text, vi: "Thiết bị", en: "Device", modes: 0, order: O_DEFAULT },
    OptMeta { key: "select-usb", kind: OptKind::Flag, vi: "Chọn thiết bị USB", en: "Select USB device", modes: 0, order: O_DEFAULT },
    OptMeta { key: "select-tcpip", kind: OptKind::Flag, vi: "Chọn thiết bị TCP/IP", en: "Select TCP/IP device", modes: 0, order: O_DEFAULT },
    OptMeta { key: "tcpip", kind: OptKind::Tcpip, vi: "Kết nối TCP/IP", en: "TCP/IP connect", modes: 0, order: O_DEFAULT },
    OptMeta { key: "port", kind: OptKind::Int, vi: "Cổng kết nối", en: "Port", modes: 0, order: O_DEFAULT },
    OptMeta { key: "tunnel-host", kind: OptKind::Text, vi: "Host tunnel", en: "Tunnel host", modes: 0, order: O_DEFAULT },
    OptMeta { key: "tunnel-port", kind: OptKind::Int, vi: "Cổng tunnel", en: "Tunnel port", modes: 0, order: O_DEFAULT },
    OptMeta { key: "push-target", kind: OptKind::Path, vi: "Thư mục đẩy tệp", en: "Push target", modes: 0, order: O_DEFAULT },
    // ---- virtual display ----
    OptMeta { key: "new-display", kind: OptKind::NewDisplay, vi: "Màn hình ảo", en: "Virtual display", modes: MODE_ND | MODE_APP, order: 2 },
    OptMeta { key: "start-app", kind: OptKind::Text, vi: "Ứng dụng cần mở", en: "App to start", modes: MODE_ND | MODE_APP, order: 3 },
    OptMeta { key: "flex-display", kind: OptKind::Flag, vi: "Màn hình co giãn", en: "Flex display", modes: MODE_ND, order: 4 },
    OptMeta { key: "no-vd-system-decorations", kind: OptKind::Flag, vi: "Ẩn thanh hệ thống màn hình ảo", en: "Hide VD system decorations", modes: MODE_ND, order: 5 },
    OptMeta { key: "no-vd-destroy-content", kind: OptKind::Flag, vi: "Giữ nội dung khi đóng màn hình ảo", en: "Keep VD content on close", modes: MODE_ND, order: 6 },
    OptMeta { key: "display-id", kind: OptKind::Int, vi: "ID màn hình", en: "Display ID", modes: 0, order: O_DEFAULT },
    OptMeta { key: "list-displays", kind: OptKind::Flag, vi: "Liệt kê màn hình", en: "List displays", modes: 0, order: O_DEFAULT },
    // ---- camera ----
    OptMeta { key: "camera-id", kind: OptKind::Text, vi: "ID camera", en: "Camera ID", modes: MODE_CAMERA, order: 11 },
    OptMeta { key: "camera-facing", kind: OptKind::Enum(&["front", "back", "external"]), vi: "Hướng camera", en: "Camera facing", modes: MODE_CAMERA, order: 13 },
    OptMeta { key: "camera-size", kind: OptKind::Text, vi: "Kích thước camera", en: "Camera size", modes: MODE_CAMERA, order: 15 },
    OptMeta { key: "camera-ar", kind: OptKind::Text, vi: "Tỉ lệ camera", en: "Camera aspect ratio", modes: MODE_CAMERA, order: 17 },
    OptMeta { key: "camera-fps", kind: OptKind::Int, vi: "FPS camera", en: "Camera FPS", modes: MODE_CAMERA, order: 19 },
    OptMeta { key: "camera-high-speed", kind: OptKind::Flag, vi: "Camera tốc độ cao", en: "Camera high speed", modes: MODE_CAMERA, order: 21 },
    OptMeta { key: "camera-torch", kind: OptKind::Flag, vi: "Bật đèn flash", en: "Camera torch", modes: MODE_CAMERA, order: 23 },
    OptMeta { key: "camera-zoom", kind: OptKind::Float, vi: "Thu phóng camera", en: "Camera zoom", modes: MODE_CAMERA, order: 25 },
    OptMeta { key: "list-cameras", kind: OptKind::Flag, vi: "Liệt kê camera", en: "List cameras", modes: 0, order: O_DEFAULT },
    OptMeta { key: "list-camera-sizes", kind: OptKind::Flag, vi: "Liệt kê kích thước camera", en: "List camera sizes", modes: 0, order: O_DEFAULT },
    // ---- video ----
    OptMeta { key: "video-bit-rate", kind: OptKind::Text, vi: "Bitrate video", en: "Video bitrate", modes: MODE_MIRROR | MODE_ND | MODE_CAMERA | MODE_APP | MODE_RECORD, order: 10 },
    OptMeta { key: "max-size", kind: OptKind::Int, vi: "Kích thước tối đa", en: "Max size", modes: MODE_MIRROR | MODE_RECORD, order: 20 },
    OptMeta { key: "max-fps", kind: OptKind::Int, vi: "FPS tối đa", en: "Max FPS", modes: MODE_MIRROR | MODE_ND | MODE_CAMERA | MODE_APP | MODE_RECORD, order: 30 },
    OptMeta { key: "video-codec", kind: OptKind::Enum(&["h264", "h265", "av1", "vp8", "vp9"]), vi: "Codec video", en: "Video codec", modes: MODE_MIRROR | MODE_CAMERA, order: 40 },
    OptMeta { key: "hwdec", kind: OptKind::Enum(&["auto", "disabled", "vaapi", "d3d11va", "videotoolbox"]), vi: "Giải mã phần cứng", en: "Hardware decoding", modes: MODE_MIRROR, order: 50 },
    OptMeta { key: "video-source", kind: OptKind::Enum(&["display", "camera"]), vi: "Nguồn video", en: "Video source", modes: 0, order: O_DEFAULT },
    OptMeta { key: "video-encoder", kind: OptKind::Text, vi: "Encoder video", en: "Video encoder", modes: 0, order: O_DEFAULT },
    OptMeta { key: "video-codec-options", kind: OptKind::Text, vi: "Tuỳ chọn codec video", en: "Video codec options", modes: 0, order: O_DEFAULT },
    OptMeta { key: "video-buffer", kind: OptKind::Int, vi: "Bộ đệm video (ms)", en: "Video buffer (ms)", modes: 0, order: O_DEFAULT },
    OptMeta { key: "list-encoders", kind: OptKind::Flag, vi: "Liệt kê encoder", en: "List encoders", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-video", kind: OptKind::Flag, vi: "Tắt video", en: "No video", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-video-playback", kind: OptKind::Flag, vi: "Không phát video", en: "No video playback", modes: 0, order: O_DEFAULT },
    OptMeta { key: "ignore-video-encoder-constraints", kind: OptKind::Flag, vi: "Bỏ ràng buộc encoder", en: "Ignore encoder constraints", modes: 0, order: O_DEFAULT },
    OptMeta { key: "crop", kind: OptKind::Text, vi: "Cắt khung hình", en: "Crop", modes: 0, order: O_DEFAULT },
    OptMeta { key: "angle", kind: OptKind::Float, vi: "Góc xoay", en: "Angle", modes: 0, order: O_DEFAULT },
    OptMeta { key: "min-size-alignment", kind: OptKind::Enum(&["1", "2", "4", "8", "16"]), vi: "Căn kích thước tối thiểu", en: "Min size alignment", modes: 0, order: O_DEFAULT },
    // ---- audio ----
    OptMeta { key: "audio-source", kind: OptKind::Enum(&["output", "playback", "mic", "mic-unprocessed", "mic-camcorder", "mic-voice-recognition", "mic-voice-communication", "voice-call", "voice-call-uplink", "voice-call-downlink", "voice-performance"]), vi: "Nguồn âm thanh", en: "Audio source", modes: MODE_MIRROR | MODE_ND | MODE_CAMERA, order: 60 },
    OptMeta { key: "audio-bit-rate", kind: OptKind::Text, vi: "Bitrate âm thanh", en: "Audio bitrate", modes: MODE_ND | MODE_CAMERA, order: 62 },
    OptMeta { key: "audio-codec", kind: OptKind::Enum(&["opus", "aac", "flac", "raw"]), vi: "Codec âm thanh", en: "Audio codec", modes: MODE_ND | MODE_CAMERA, order: 64 },
    OptMeta { key: "audio-buffer", kind: OptKind::Int, vi: "Bộ đệm âm thanh (ms)", en: "Audio buffer (ms)", modes: 0, order: O_DEFAULT },
    OptMeta { key: "audio-output-buffer", kind: OptKind::Int, vi: "Bộ đệm loa máy tính (ms)", en: "Speaker buffer (ms)", modes: 0, order: O_DEFAULT },
    OptMeta { key: "audio-encoder", kind: OptKind::Text, vi: "Encoder âm thanh", en: "Audio encoder", modes: 0, order: O_DEFAULT },
    OptMeta { key: "audio-codec-options", kind: OptKind::Text, vi: "Tuỳ chọn codec âm thanh", en: "Audio codec options", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-audio", kind: OptKind::Flag, vi: "Tắt âm thanh", en: "No audio", modes: MODE_MIRROR | MODE_APP | MODE_RECORD, order: 70 },
    OptMeta { key: "no-audio-playback", kind: OptKind::Flag, vi: "Không phát âm thanh trên máy", en: "No audio playback", modes: 0, order: O_DEFAULT },
    OptMeta { key: "audio-dup", kind: OptKind::Flag, vi: "Nhân đôi âm thanh", en: "Audio dup", modes: 0, order: O_DEFAULT },
    OptMeta { key: "require-audio", kind: OptKind::Flag, vi: "Bắt buộc có âm thanh", en: "Require audio", modes: 0, order: O_DEFAULT },
    // ---- input ----
    OptMeta { key: "keyboard", kind: OptKind::Enum(&["disabled", "sdk", "uhid", "aoa"]), vi: "Bàn phím", en: "Keyboard", modes: MODE_MIRROR | MODE_ND | MODE_OTG, order: 80 },
    OptMeta { key: "mouse", kind: OptKind::Enum(&["disabled", "sdk", "uhid", "aoa"]), vi: "Chuột", en: "Mouse", modes: MODE_MIRROR | MODE_ND | MODE_OTG, order: 90 },
    OptMeta { key: "gamepad", kind: OptKind::Enum(&["disabled", "uhid", "aoa"]), vi: "Tay cầm", en: "Gamepad", modes: MODE_MIRROR, order: 100 },
    OptMeta { key: "otg", kind: OptKind::Flag, vi: "Chế độ OTG", en: "OTG mode", modes: MODE_OTG, order: 105 },
    OptMeta { key: "mouse-bind", kind: OptKind::Text, vi: "Gán nút chuột", en: "Mouse bindings", modes: 0, order: O_DEFAULT },
    OptMeta { key: "shortcut-mod", kind: OptKind::Text, vi: "Phím tắt phụ", en: "Shortcut modifier", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-key-repeat", kind: OptKind::Flag, vi: "Không lặp phím", en: "No key repeat", modes: 0, order: O_DEFAULT },
    OptMeta { key: "raw-key-events", kind: OptKind::Flag, vi: "Sự kiện phím thô", en: "Raw key events", modes: 0, order: O_DEFAULT },
    OptMeta { key: "prefer-text", kind: OptKind::Flag, vi: "Ưu tiên chữ", en: "Prefer text", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-mouse-hover", kind: OptKind::Flag, vi: "Không hover chuột", en: "No mouse hover", modes: 0, order: O_DEFAULT },
    OptMeta { key: "legacy-paste", kind: OptKind::Flag, vi: "Dán kiểu cũ", en: "Legacy paste", modes: 0, order: O_DEFAULT },
    OptMeta { key: "display-ime-policy", kind: OptKind::Enum(&["local", "fallback", "hide"]), vi: "Chính sách bàn phím ảo", en: "IME policy", modes: 0, order: O_DEFAULT },
    // ---- window / device state ----
    OptMeta { key: "turn-screen-off", kind: OptKind::Flag, vi: "Tắt màn hình điện thoại", en: "Turn screen off", modes: MODE_MIRROR, order: 110 },
    OptMeta { key: "stay-awake", kind: OptKind::Flag, vi: "Giữ máy luôn thức", en: "Stay awake", modes: MODE_MIRROR, order: 120 },
    OptMeta { key: "show-touches", kind: OptKind::Flag, vi: "Hiện điểm chạm", en: "Show touches", modes: MODE_MIRROR, order: 130 },
    OptMeta { key: "always-on-top", kind: OptKind::Flag, vi: "Cửa sổ luôn trên cùng", en: "Always on top", modes: MODE_MIRROR, order: 140 },
    OptMeta { key: "fullscreen", kind: OptKind::Flag, vi: "Toàn màn hình", en: "Fullscreen", modes: MODE_MIRROR, order: 150 },
    OptMeta { key: "window-width", kind: OptKind::Int, vi: "Rộng cửa sổ", en: "Window width", modes: MODE_MIRROR, order: 160 },
    OptMeta { key: "window-height", kind: OptKind::Int, vi: "Cao cửa sổ", en: "Window height", modes: MODE_MIRROR, order: 170 },
    OptMeta { key: "no-control", kind: OptKind::Flag, vi: "Chỉ xem, không điều khiển", en: "No control", modes: MODE_MIRROR, order: 180 },
    OptMeta { key: "record", kind: OptKind::Path, vi: "Tệp ghi hình", en: "Record file", modes: MODE_MIRROR | MODE_RECORD, order: 190 },
    OptMeta { key: "record-format", kind: OptKind::Text, vi: "Định dạng ghi", en: "Record format", modes: MODE_RECORD, order: 200 },
    OptMeta { key: "record-orientation", kind: OptKind::Orientation, vi: "Hướng khi ghi", en: "Record orientation", modes: MODE_RECORD, order: 210 },
    OptMeta { key: "time-limit", kind: OptKind::Int, vi: "Giới hạn thời gian (s)", en: "Time limit (s)", modes: MODE_RECORD, order: 220 },
    OptMeta { key: "no-playback", kind: OptKind::Flag, vi: "Không phát lại", en: "No playback", modes: 0, order: 230 },
    OptMeta { key: "no-window", kind: OptKind::Flag, vi: "Tắt cửa sổ", en: "No window", modes: 0, order: 240 },
    OptMeta { key: "window-title", kind: OptKind::Text, vi: "Tiêu đề cửa sổ", en: "Window title", modes: 0, order: O_DEFAULT },
    OptMeta { key: "window-x", kind: OptKind::Int, vi: "Toạ độ X cửa sổ", en: "Window X", modes: 0, order: O_DEFAULT },
    OptMeta { key: "window-y", kind: OptKind::Int, vi: "Toạ độ Y cửa sổ", en: "Window Y", modes: 0, order: O_DEFAULT },
    OptMeta { key: "window-borderless", kind: OptKind::Flag, vi: "Cửa sổ không viền", en: "Borderless window", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-window-aspect-ratio-lock", kind: OptKind::Flag, vi: "Không khoá tỉ lệ cửa sổ", en: "No aspect ratio lock", modes: 0, order: O_DEFAULT },
    OptMeta { key: "render-fit", kind: OptKind::Enum(&["letterbox", "stretched", "unscaled"]), vi: "Cách khớp khung hình", en: "Render fit", modes: 0, order: O_DEFAULT },
    OptMeta { key: "render-driver", kind: OptKind::Text, vi: "Driver render", en: "Render driver", modes: 0, order: O_DEFAULT },
    OptMeta { key: "background-color", kind: OptKind::Text, vi: "Màu nền", en: "Background color", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-mipmaps", kind: OptKind::Flag, vi: "Tắt mipmaps", en: "No mipmaps", modes: 0, order: O_DEFAULT },
    OptMeta { key: "display-orientation", kind: OptKind::Orientation, vi: "Hướng hiển thị", en: "Display orientation", modes: 0, order: O_DEFAULT },
    OptMeta { key: "capture-orientation", kind: OptKind::Orientation, vi: "Hướng thu hình", en: "Capture orientation", modes: 0, order: O_DEFAULT },
    OptMeta { key: "orientation", kind: OptKind::Orientation, vi: "Hướng màn hình", en: "Orientation", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-cleanup", kind: OptKind::Flag, vi: "Không dọn dẹp", en: "No cleanup", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-clipboard-autosync", kind: OptKind::Flag, vi: "Tắt đồng bộ clipboard", en: "No clipboard autosync", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-downsize-on-error", kind: OptKind::Flag, vi: "Không giảm kích thước khi lỗi", en: "No downsize on error", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-terminal-title", kind: OptKind::Flag, vi: "Không đổi tiêu đề terminal", en: "No terminal title", modes: 0, order: O_DEFAULT },
    OptMeta { key: "power-off-on-close", kind: OptKind::Flag, vi: "Tắt máy khi đóng", en: "Power off on close", modes: 0, order: O_DEFAULT },
    OptMeta { key: "no-power-on", kind: OptKind::Flag, vi: "Không bật máy khi kết nối", en: "No power on", modes: 0, order: O_DEFAULT },
    OptMeta { key: "keep-active", kind: OptKind::Flag, vi: "Giữ máy hoạt động", en: "Keep active", modes: 0, order: O_DEFAULT },
    OptMeta { key: "screen-off-timeout", kind: OptKind::Int, vi: "Hẹn tắt màn hình (s)", en: "Screen off timeout (s)", modes: 0, order: O_DEFAULT },
    OptMeta { key: "disable-screensaver", kind: OptKind::Flag, vi: "Tắt trình bảo vệ màn hình", en: "Disable screensaver", modes: 0, order: O_DEFAULT },
    OptMeta { key: "kill-adb-on-close", kind: OptKind::Flag, vi: "Kết thúc adb khi đóng", en: "Kill adb on close", modes: 0, order: O_DEFAULT },
    OptMeta { key: "force-adb-forward", kind: OptKind::Flag, vi: "Buộc adb forward", en: "Force adb forward", modes: 0, order: O_DEFAULT },
    OptMeta { key: "pause-on-exit", kind: OptKind::Enum(&["true", "false", "if-error"]), vi: "Dừng khi thoát", en: "Pause on exit", modes: 0, order: O_DEFAULT },
    OptMeta { key: "verbosity", kind: OptKind::Enum(&["verbose", "debug", "info", "warn", "error"]), vi: "Mức log", en: "Verbosity", modes: 0, order: O_DEFAULT },
    OptMeta { key: "print-fps", kind: OptKind::Flag, vi: "In FPS", en: "Print FPS", modes: 0, order: O_DEFAULT },
    OptMeta { key: "list-apps", kind: OptKind::Flag, vi: "Liệt kê ứng dụng", en: "List apps", modes: 0, order: O_DEFAULT },
    OptMeta { key: "v4l2-sink", kind: OptKind::Path, vi: "V4L2 sink", en: "V4L2 sink", modes: 0, order: O_DEFAULT },
    OptMeta { key: "v4l2-buffer", kind: OptKind::Int, vi: "Bộ đệm V4L2 (ms)", en: "V4L2 buffer (ms)", modes: 0, order: O_DEFAULT },
    OptMeta { key: "help", kind: OptKind::Flag, vi: "Trợ giúp", en: "Help", modes: 0, order: O_DEFAULT },
    OptMeta { key: "version", kind: OptKind::Flag, vi: "Phiên bản", en: "Version", modes: 0, order: O_DEFAULT },
];

pub fn meta(key: &str) -> Option<&'static OptMeta> {
    META.iter().find(|m| m.key == key)
}

/// Internal: one option header waiting for its description lines.
struct Pend {
    long: String,
    short: Option<char>,
    arg: ArgSpec,
}

fn commit(pending: &mut Option<Pend>, desc: &mut String, out: &mut Vec<OptSpec>) {
    if let Some(p) = pending.take() {
        out.push(OptSpec { long: p.long, short: p.short, arg: p.arg, desc: desc.trim().to_string() });
    }
    desc.clear();
}

/// Extract "5.0.1" from a "scrcpy 5.0.1 <url>" line (searches all lines).
fn version_from_text(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("scrcpy ") {
            let tok = rest.split_whitespace().next().unwrap_or("");
            if tok.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                return Some(tok.to_string());
            }
        }
    }
    None
}

/// Parse `    -b, --video-bit-rate=value` / `    --no-audio` / `    --new-display[...]`.
fn parse_header(body: &str) -> Option<Pend> {
    let mut long_tok: Option<&str> = None;
    let mut short: Option<char> = None;
    for tok in body.split(',') {
        let t = tok.trim();
        if t.starts_with("--") {
            long_tok = Some(t);
        } else if t.starts_with('-') && t.chars().count() >= 2 {
            if let Some(c) = t.chars().nth(1) {
                if c != '-' {
                    short = Some(c);
                }
            }
        }
    }
    // long name is mandatory: short-only entries (-G, -K, -M) are not usable from the UI
    let tok = long_tok?;
    let name_full = &tok[2..];
    let eq = name_full.find('=');
    let br = name_full.find('[');
    let cut = match (eq, br) {
        (Some(e), Some(b)) => e.min(b),
        (Some(e), None) => e,
        (None, Some(b)) => b,
        (None, None) => name_full.len(),
    };
    let long = name_full[..cut].to_string();
    let arg = match (eq, br) {
        (Some(e), Some(b)) if b < e => ArgSpec::Optional(optional_arg(&name_full[b..])),
        (Some(e), _) => ArgSpec::Required(name_full[e + 1..].to_string()),
        (None, Some(b)) => ArgSpec::Optional(optional_arg(&name_full[b..])),
        (None, None) => ArgSpec::None,
    };
    Some(Pend { long, short, arg })
}

/// `[=[<w>x<h>][/<dpi>]]` -> `[<w>x<h>]`; `[=mode]` -> `mode`; `[=[+]ip[:port]]` -> `[+]`.
fn optional_arg(s: &str) -> String {
    let rest = s.strip_prefix('[').unwrap_or(s);
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    match first_bracket_group(rest) {
        Some(g) => g,
        None => rest.trim_end_matches(']').to_string(),
    }
}

fn first_bracket_group(s: &str) -> Option<String> {
    let start = s.find('[')?;
    let mut depth = 0i32;
    for (off, c) in s[start..].char_indices() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(s[start..start + off + 1].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

/// Parse a raw help text (stdout of `scrcpy --help`).
pub fn parse_help(text: &str) -> HelpSpec {
    let mut spec = HelpSpec::default();
    let mut pending: Option<Pend> = None;
    let mut desc = String::new();
    let mut in_options = false;

    for raw in text.lines() {
        let line = raw.trim_end();
        let indent = line.chars().take_while(|c| *c == ' ').count();
        let body = line.trim_start();

        if body.is_empty() {
            commit(&mut pending, &mut desc, &mut spec.options);
            continue;
        }
        if indent == 0 {
            commit(&mut pending, &mut desc, &mut spec.options);
            if spec.version.is_empty() {
                if let Some(v) = version_from_text(body) {
                    spec.version = v;
                }
            }
            // only the "Options:" section is relevant; Shortcuts/Env/Exit are ignored
            in_options = body == "Options:";
            continue;
        }
        if !in_options {
            continue;
        }
        if (4..8).contains(&indent) && body.starts_with('-') {
            commit(&mut pending, &mut desc, &mut spec.options);
            pending = parse_header(body);
        } else if (8..12).contains(&indent) {
            // description continuation (8..11 spaces); 12+ are example commands
            if pending.is_some() {
                if !desc.is_empty() {
                    desc.push('\n');
                }
                desc.push_str(body);
            }
        }
    }
    commit(&mut pending, &mut desc, &mut spec.options);
    spec
}

fn run_core(exe: &Path, arg: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    let out = Command::new(exe).arg(arg).creation_flags(0x0800_0000).output().ok()?;
    let mut s = String::new();
    s.push_str(&String::from_utf8_lossy(&out.stdout));
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Run `scrcpy --version` and `scrcpy --help` and return the parsed spec.
pub fn load_help(exe: &Path) -> Option<HelpSpec> {
    let help = run_core(exe, "--help")?;
    let mut spec = parse_help(&help);
    if spec.options.is_empty() {
        return None;
    }
    if let Some(ver) = run_core(exe, "--version").and_then(|t| version_from_text(&t)) {
        spec.version = ver;
    }
    Some(spec)
}

pub fn kind_of(spec: Option<&OptSpec>, m: Option<&OptMeta>) -> OptKind {
    if let Some(m) = m {
        return m.kind;
    }
    match spec {
        Some(s) => match s.arg {
            ArgSpec::None => OptKind::Flag,
            _ => OptKind::Text,
        },
        None => OptKind::Flag,
    }
}

pub fn label(key: &str, lang: Lang) -> String {
    if let Some(m) = meta(key) {
        let pick = match lang {
            Lang::Vi => m.vi,
            Lang::En => m.en,
        };
        if !pick.is_empty() {
            return pick.to_string();
        }
        // fall back to the other language before auto-titling
        let other = if m.vi.is_empty() { m.en } else { m.vi };
        if !other.is_empty() {
            return other.to_string();
        }
    }
    util::title_from_key(key)
}

// Curated Basic sections, hand-ordered per mode (a single global `order`
// cannot express the different priorities of each mode).
static BASIC_MIRROR: &[&str] = &[
    "video-bit-rate",
    "max-size",
    "max-fps",
    "video-codec",
    "hwdec",
    "audio-source",
    "no-audio",
    "keyboard",
    "mouse",
    "gamepad",
    "turn-screen-off",
    "stay-awake",
    "show-touches",
    "always-on-top",
    "fullscreen",
    "window-width",
    "window-height",
    "no-control",
    "record",
];

static BASIC_ND: &[&str] = &[
    "new-display",
    "flex-display",
    "start-app",
    "no-vd-system-decorations",
    "no-vd-destroy-content",
    "audio-source",
    "audio-bit-rate",
    "audio-codec",
    "video-bit-rate",
    "max-fps",
    "keyboard",
    "mouse",
];

static BASIC_CAMERA: &[&str] = &[
    "camera-id",
    "camera-facing",
    "camera-size",
    "camera-ar",
    "camera-fps",
    "camera-high-speed",
    "camera-torch",
    "camera-zoom",
    "video-bit-rate",
    "video-codec",
    "audio-source",
    "audio-bit-rate",
    "audio-codec",
];

static BASIC_APP: &[&str] = &["start-app", "new-display", "no-audio", "video-bit-rate", "max-fps"];

static BASIC_RECORD: &[&str] = &[
    "record",
    "record-format",
    "record-orientation",
    "time-limit",
    "no-audio",
    "video-bit-rate",
    "max-size",
    "max-fps",
];

static BASIC_OTG: &[&str] = &["otg", "keyboard", "mouse"];

/// Curated basic keys for a mode, ordered.
pub fn basic_keys(mode: Mode) -> &'static [&'static str] {
    match mode {
        Mode::Mirror => BASIC_MIRROR,
        Mode::NewDisplay => BASIC_ND,
        Mode::Camera => BASIC_CAMERA,
        Mode::App => BASIC_APP,
        Mode::RecordOnly => BASIC_RECORD,
        Mode::Otg => BASIC_OTG,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Built {
    pub args: Vec<String>,
    pub warnings: Vec<String>,
    pub command: String,
}

/// Append one `--key[=value]` according to the argument spec.
/// Returns true when the argument was actually emitted.
fn emit_opt(b: &mut Built, key: &str, value: &str, arg: &ArgSpec) -> bool {
    let v = value.trim();
    match arg {
        ArgSpec::None => {
            b.args.push(format!("--{key}"));
            true
        }
        ArgSpec::Required(_) => {
            if v.is_empty() {
                b.warnings.push(format!("Thiếu giá trị cho --{key}"));
                false
            } else {
                b.args.push(format!("--{key}={v}"));
                true
            }
        }
        ArgSpec::Optional(_) => {
            if v.is_empty() {
                b.args.push(format!("--{key}"));
            } else {
                b.args.push(format!("--{key}={v}"));
            }
            true
        }
    }
}

fn has(args: &[&str], key: &str) -> bool {
    args.iter().any(|k| *k == key)
}

/// Build argv for one instance.
/// `record_file` is the resolved absolute recording path when recording is enabled.
pub fn build(cfg: &InstanceCfg, spec: Option<&HelpSpec>, scrcpy_exe: &Path, record_file: Option<&str>) -> Built {
    let mut b = Built::default();
    let mut emitted: Vec<&str> = Vec::new();

    let core_name = match spec.map(|s| s.version.as_str()) {
        Some(v) if !v.is_empty() => format!("Core scrcpy {v}"),
        _ => "Core scrcpy".to_string(),
    };

    // a. device serial
    if !cfg.device.trim().is_empty() {
        b.args.push("-s".to_string());
        b.args.push(cfg.device.trim().to_string());
    }

    // b. options in help order (unknown-to-core options are skipped with a warning)
    match spec {
        Some(s) => {
            for o in &s.options {
                if let Some(val) = cfg.opts.get(o.long.as_str()) {
                    if emit_opt(&mut b, &o.long, val, &o.arg) {
                        emitted.push(o.long.as_str());
                    }
                }
            }
            for k in cfg.opts.keys() {
                if s.get(k).is_none() {
                    b.warnings.push(format!("{core_name} không hỗ trợ --{k}"));
                }
            }
        }
        None => {
            for (k, v) in &cfg.opts {
                // without a spec we cannot know the real arg kind: empty -> bare flag
                let arg = if v.trim().is_empty() { ArgSpec::None } else { ArgSpec::Optional(String::new()) };
                emit_opt(&mut b, k, v, &arg);
                emitted.push(k.as_str());
            }
        }
    }

    // c. virtual display must be present in NewDisplay mode
    if cfg.mode == Mode::NewDisplay && !cfg.opts.contains_key("new-display") && !has(&emitted, "new-display") {
        if spec.map_or(true, |s| s.supports("new-display")) {
            b.args.push("--new-display".to_string());
        } else {
            b.warnings.push(format!("{core_name} không hỗ trợ --new-display"));
        }
    }

    // d. start-app (optionally force-stop)
    let pkg = cfg.app_pkg.trim();
    if !pkg.is_empty() || cfg.mode == Mode::App {
        if pkg.is_empty() {
            b.warnings.push("Chưa chọn ứng dụng để mở".to_string());
        } else if has(&emitted, "start-app") {
            // already emitted from cfg.opts
        } else if spec.map_or(true, |s| s.supports("start-app")) {
            let mut v = pkg.to_string();
            if cfg.app_force_stop && !v.starts_with('+') && !v.starts_with('?') {
                v.insert(0, '+');
            }
            b.args.push(format!("--start-app={v}"));
        } else {
            b.warnings.push(format!("{core_name} không hỗ trợ --start-app"));
        }
    }

    // e. recording
    if cfg.record && !has(&emitted, "record") {
        if !spec.map_or(true, |s| s.supports("record")) {
            b.warnings.push(format!("{core_name} không hỗ trợ --record"));
        } else {
            let path = record_file.map(|p| p.trim()).filter(|p| !p.is_empty());
            match path {
                Some(p) => b.args.push(format!("--record={p}")),
                None if cfg.record_path.trim().is_empty() => {
                    b.warnings.push("Chưa có đường dẫn ghi hình".to_string())
                }
                None => b.args.push(format!("--record={}", cfg.record_path.trim())),
            }
        }
    }

    // f. window title (only when the core supports it and the user did not set one)
    if !cfg.opts.contains_key("window-title") && spec.map_or(true, |s| s.supports("window-title")) {
        b.args.push(format!("--window-title={}", cfg.display_name()));
    }

    // g. raw extra arguments, verbatim
    b.args.extend(util::split_args(&cfg.extra_args));

    let exe_name = scrcpy_exe
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| scrcpy_exe.to_string_lossy().to_string());
    let mut command = util::quote(&exe_name);
    for a in &b.args {
        command.push(' ');
        command.push_str(&util::quote(a));
    }
    b.command = command;
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_HELP: &str = concat!(
        "scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>\n",
        "Usage: scrcpy.exe [options]\n",
        "\n",
        "Options:\n",
        "\n",
        "    -b, --video-bit-rate=value\n",
        "        Encode the video at the given bit rate.\n",
        "        Default is 8M (8000000).\n",
        "\n",
        "    --new-display[=[<width>x<height>][/<dpi>]]\n",
        "        Create a new display.\n",
        "        Examples:\n",
        "            scrcpy --new-display=1920x1080\n",
        "\n",
        "    --pause-on-exit[=mode]\n",
        "        Pause on exit.\n",
        "\n",
        "    -G\n",
        "        Same as --gamepad=uhid.\n",
        "\n",
        "    --start-app=name\n",
        "        Start an app.\n",
        "\n",
        "    -r, --record=file.mp4\n",
        "        Record to a file.\n",
        "\n",
        "    --window-title=text\n",
        "        Set the window title.\n",
        "\n",
        "    --no-audio\n",
        "        Disable audio forwarding.\n",
        "\n",
        "Shortcuts:\n",
        "\n",
        "    MOD+f\n",
        "        Switch fullscreen mode\n",
    );

    #[test]
    fn parse_help_smoke() {
        let sample = "scrcpy 5.0.1 <https://github.com/Genymobile/scrcpy>\nUsage: scrcpy.exe [options]\nOptions:\n    -b, --video-bit-rate=value\n        Encode the video at the given bit rate.\n    --new-display[=[<width>x<height>][/<dpi>]]\n        Create a new display.\n    --no-audio\n        Disable audio forwarding.\n";
        let spec = parse_help(sample);
        assert!(spec.supports("video-bit-rate"));
        assert!(spec.supports("no-audio"));
        assert_eq!(spec.get("new-display").unwrap().arg, ArgSpec::Optional("[<width>x<height>]".into()));
    }

    #[test]
    fn parses_real_scrcpy_5_help() {
        let text = include_str!("fixtures/scrcpy_help_5.0.1.txt");
        let spec = parse_help(text);
        assert_eq!(spec.version, "5.0.1");
        assert!(spec.options.len() >= 100, "parsed {} options", spec.options.len());
        for key in [
            "video-bit-rate", "no-audio", "new-display", "start-app", "record",
            "tcpip", "otg", "pause-on-exit", "video-source", "audio-source", "flex-display",
        ] {
            assert!(spec.supports(key), "missing {key}");
        }
        assert_eq!(spec.get("new-display").unwrap().arg, ArgSpec::Optional("[<width>x<height>]".into()));
        assert_eq!(spec.get("record").unwrap().short, Some('r'));
        assert!(spec.get("keyboard").unwrap().desc.contains("uhid"));
        // short-only -G/-K/-M must be skipped, and other sections ignored
        assert!(!spec.supports("G"));
        assert!(!spec.options.iter().any(|o| o.long == "help" && o.short.is_none()));
    }


    #[test]
    fn parse_help_kinds_and_sections() {
        let spec = parse_help(SAMPLE_HELP);
        assert_eq!(spec.version, "5.0.1");
        // short-only "-G" has no long name -> skipped
        assert_eq!(spec.options.len(), 7);
        assert!(!spec.supports("help"));

        let b = spec.get("video-bit-rate").unwrap();
        assert_eq!(b.short, Some('b'));
        assert_eq!(b.arg, ArgSpec::Required("value".into()));
        assert!(!b.desc.is_empty());

        assert_eq!(spec.get("no-audio").unwrap().arg, ArgSpec::None);
        assert_eq!(spec.get("record").unwrap().short, Some('r'));
        assert_eq!(spec.get("record").unwrap().arg, ArgSpec::Required("file.mp4".into()));

        // optional argument without '='
        assert_eq!(spec.get("pause-on-exit").unwrap().arg, ArgSpec::Optional("mode".into()));

        // example lines (indent 12) are not part of the description
        let nd = spec.get("new-display").unwrap().desc.clone();
        assert!(nd.contains("Create a new display."));
        assert!(!nd.contains("1920x1080"));

        // other sections are ignored
        assert!(spec.get("fullscreen").is_none());
        // order follows the help output
        assert_eq!(spec.options[0].long, "video-bit-rate");
        assert_eq!(spec.options[1].long, "new-display");
    }

    #[test]
    fn build_app_mode_with_record() {
        let mut cfg = InstanceCfg::new("My Phone", "SER123", Mode::App);
        cfg.app_pkg = "com.example.app".into();
        cfg.app_force_stop = true;
        cfg.record = true;
        cfg.record_path = r"C:\rec.mp4".into();
        cfg.opts.insert("video-bit-rate".into(), "4M".into());
        let spec = parse_help(SAMPLE_HELP);
        let b = build(&cfg, Some(&spec), Path::new(r"C:\scrcpy\scrcpy.exe"), Some(r"C:\rec\a.mp4"));
        assert!(b.warnings.is_empty(), "warnings: {:?}", b.warnings);
        assert_eq!(b.args[0], "-s");
        assert_eq!(b.args[1], "SER123");
        assert!(b.args.iter().any(|a| a == "--video-bit-rate=4M"));
        assert!(b.args.iter().any(|a| a == "--start-app=+com.example.app"));
        assert!(b.args.iter().any(|a| a == r"--record=C:\rec\a.mp4"));
        assert!(b.args.iter().any(|a| a == "--window-title=My Phone"));
        assert!(b.command.starts_with("scrcpy.exe -s SER123"));
        assert!(b.command.contains("My Phone"));
    }

    #[test]
    fn build_new_display_once() {
        let cfg = InstanceCfg::new("nd", "S1", Mode::NewDisplay);
        let spec = parse_help(SAMPLE_HELP);
        let b = build(&cfg, Some(&spec), Path::new("scrcpy.exe"), None);
        assert_eq!(b.args.iter().filter(|a| *a == "--new-display").count(), 1);
        // bare --new-display when the option exists in opts with an empty value
        assert!(b.warnings.is_empty(), "warnings: {:?}", b.warnings);
    }

    #[test]
    fn build_warns_on_old_core() {
        let mut cfg = InstanceCfg::new("old", "", Mode::Mirror);
        cfg.opts.insert("otg".into(), String::new());
        let mut spec = HelpSpec::default();
        spec.version = "2.4".into();
        spec.options.push(OptSpec {
            long: "video-bit-rate".into(),
            short: Some('b'),
            arg: ArgSpec::Required("value".into()),
            desc: String::new(),
        });
        let b = build(&cfg, Some(&spec), Path::new("scrcpy.exe"), None);
        assert!(b.warnings.iter().any(|w| w.contains("không hỗ trợ --otg")), "{:?}", b.warnings);
        assert!(b.warnings.iter().any(|w| w.contains("scrcpy 2.4")));
        assert!(!b.args.iter().any(|a| a.contains("otg")));
    }

    #[test]
    fn build_record_without_path_warns() {
        let mut cfg = InstanceCfg::new("r", "", Mode::RecordOnly);
        cfg.record = true;
        cfg.record_path.clear();
        let spec = parse_help(SAMPLE_HELP);
        let b = build(&cfg, Some(&spec), Path::new("scrcpy.exe"), None);
        assert!(b.warnings.iter().any(|w| w == "Chưa có đường dẫn ghi hình"), "{:?}", b.warnings);
    }

    #[test]
    fn kind_of_fallback() {
        let flag = OptSpec { long: "no-audio".into(), short: None, arg: ArgSpec::None, desc: String::new() };
        assert_eq!(kind_of(Some(&flag), None), OptKind::Flag);
        let opt = OptSpec { long: "foo".into(), short: None, arg: ArgSpec::Optional("x".into()), desc: String::new() };
        assert_eq!(kind_of(Some(&opt), None), OptKind::Text);
        assert_eq!(kind_of(None, meta("keyboard")), OptKind::Enum(&["disabled", "sdk", "uhid", "aoa"]));
        assert_eq!(kind_of(None, meta("new-display")), OptKind::NewDisplay);
        assert_eq!(kind_of(None, None), OptKind::Flag);
    }

    #[test]
    fn label_from_meta() {
        assert_eq!(label("video-bit-rate", Lang::Vi), "Bitrate video");
        assert_eq!(label("video-bit-rate", Lang::En), "Video bitrate");
        assert_eq!(label("some-unknown-key", Lang::Vi), "Some Unknown Key");
    }

    #[test]
    fn basic_keys_are_known_and_tagged() {
        for m in Mode::ALL {
            let bit = mode_bit(m);
            let keys = basic_keys(m);
            assert!(!keys.is_empty(), "mode {:?} has no basic keys", m);
            for k in keys {
                let mt = meta(k).unwrap_or_else(|| panic!("missing META for basic key {k}"));
                assert!(mt.modes & bit != 0, "META {k} is not tagged for mode {:?}", m);
            }
        }
    }

    #[test]
    fn meta_covers_all_help_options_with_args() {
        // every option carrying an argument in the real help must have a META kind
        for k in [
            "video-bit-rate", "max-size", "max-fps", "audio-source", "camera-zoom", "record", "push-target",
            "tcpip", "new-display", "start-app", "time-limit", "port", "verbosity", "pause-on-exit",
        ] {
            assert!(meta(k).is_some(), "missing META for {k}");
        }
    }
}
