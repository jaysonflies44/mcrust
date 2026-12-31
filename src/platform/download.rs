//! G6 first-launch download / bootstrap progress screen
//! state (platform glue, NOT an OG class: OG has no
//! first-launch Mojang download screen, this is McRust's
//! own honest bootstrap UI).
//!
//! Rules (Jayson-ordered, DECISIONS.md G6):
//! - Every log line is a real event reported by the Java
//!   downloader or the Rust extractor/generator; nothing
//!   is animated or invented. Indeterminate phases show
//!   an empty bar track labelled with the phase, never a
//!   fake moving fill.
//! - Byte progress, percent and speed come from real
//!   byte counts sampled by the downloader.
//! - Before the first download completes there is no OG
//!   texture/font on the device (menu_background, dirt
//!   and the ascii font ship inside the client JAR and
//!   are NOT in asset index 36, verified G6), so the
//!   bootstrap renderer uses a procedural dirt-brown
//!   fallback tile + an own 5x7 monospace bitmap font,
//!   labelled as fallback in docs/log. Once extracted
//!   OG assets exist (same launch after extract, or any
//!   later launch from cache) the screen uses the OG
//!   menu_background/dirt tiling and OG ascii font.

use std::collections::VecDeque;

/// Scrolling log cap; oldest lines drop off.
pub const MAX_LOG_LINES: usize = 200;
/// Log line height in gui units.
pub const LINE_H: f32 = 10.0;
/// Monospace-ish char advance used for truncation math
/// (tiny font advance; OG ascii averages about the same).
pub const CHAR_W: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Manifest,
    Metadata,
    JarDownload,
    JarVerify,
    Panorama,
    Sounds,
    Extract,
    Loading,
    Generating,
    Done,
    Failed,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Idle => "starting",
            Phase::Manifest => "fetching version manifest",
            Phase::Metadata => "resolving version metadata",
            Phase::JarDownload => "downloading client JAR",
            Phase::JarVerify => "verifying client JAR SHA-1",
            Phase::Panorama => "downloading title panorama",
            Phase::Sounds => "downloading sounds",
            Phase::Extract => "extracting game data",
            Phase::Loading => "loading",
            Phase::Generating => "generating world",
            Phase::Done => "done",
            Phase::Failed => "failed",
        }
    }
    /// True when no real fraction exists for this phase:
    /// the bar stays an empty track (no fake animation).
    pub fn is_indeterminate(self) -> bool {
        !matches!(
            self,
            Phase::JarDownload | Phase::Panorama | Phase::Sounds | Phase::Generating
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Info,
    Ok,
    Warn,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub elapsed_ms: u64,
    pub text: String,
    pub kind: LineKind,
}

/// Download/generating progress state shared Java -> Rust
/// (JNI events) and Rust-internal (extract/generate).
/// All timestamps are caller-supplied monotonic ms so the
/// state machine is host-testable with fixed clocks.
#[derive(Clone, Debug)]
pub struct ProgressLog {
    pub title: String,
    pub phase: Phase,
    pub lines: VecDeque<LogLine>,
    pub attempt: u32,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed_bps: Option<f64>,
    pub error: Option<String>,
    started_ms: Option<u64>,
    last_sample: Option<(u64, u64)>,
    fraction: Option<f32>,
    last_status: String,
}

impl ProgressLog {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            phase: Phase::Idle,
            lines: VecDeque::new(),
            attempt: 0,
            bytes_done: 0,
            bytes_total: 0,
            speed_bps: None,
            error: None,
            started_ms: None,
            last_sample: None,
            fraction: None,
            last_status: String::new(),
        }
    }

    fn elapsed(&self, now_ms: u64) -> u64 {
        self.started_ms
            .map(|start| now_ms.saturating_sub(start))
            .unwrap_or(0)
    }

    pub fn log(&mut self, now_ms: u64, kind: LineKind, text: impl Into<String>) {
        if self.started_ms.is_none() {
            self.started_ms = Some(now_ms);
        }
        let elapsed_ms = self.elapsed(now_ms);
        // Wrap long lines (error paths!) instead of letting
        // the renderer truncate them: full text stays
        // visible on the download screen (0.16.1 fix).
        for chunk in wrap_line(&text.into(), WRAP_CHARS) {
            self.lines.push_back(LogLine {
                elapsed_ms,
                text: chunk,
                kind,
            });
        }
        while self.lines.len() > MAX_LOG_LINES {
            self.lines.pop_front();
        }
    }

    /// Start (or retry) the bootstrap. Retry semantics are
    /// stated in the log by the caller (resume offset /
    /// verified-cache reuse); here we only reset progress
    /// counters so no stale percent survives a retry.
    pub fn begin_attempt(&mut self, now_ms: u64) {
        self.attempt += 1;
        self.error = None;
        self.bytes_done = 0;
        self.bytes_total = 0;
        self.speed_bps = None;
        self.last_sample = None;
        self.fraction = None;
        self.phase = Phase::Idle;
        if self.attempt > 1 {
            self.log(
                now_ms,
                LineKind::Warn,
                format!("retrying (attempt {})", self.attempt),
            );
        }
    }

    pub fn set_phase(&mut self, now_ms: u64, phase: Phase, text: impl Into<String>) {
        self.phase = phase;
        if phase.is_indeterminate() {
            self.fraction = None;
        }
        self.log(now_ms, LineKind::Info, text);
    }

    /// Real byte counts from the downloader. Speed is an
    /// EMA over samples at least 250 ms apart; before the
    /// second sample speed is honestly unknown (None).
    pub fn progress_bytes(&mut self, now_ms: u64, done: u64, total: u64) {
        self.bytes_total = total;
        self.bytes_done = if total > 0 { done.min(total) } else { done };
        self.fraction = if total > 0 {
            Some(self.bytes_done as f32 / total as f32)
        } else {
            None
        };
        match self.last_sample {
            None => self.last_sample = Some((now_ms, done)),
            Some((sample_ms, sample_bytes)) => {
                let dt = now_ms.saturating_sub(sample_ms);
                if dt >= 250 && done >= sample_bytes {
                    let inst = (done - sample_bytes) as f64 * 1000.0 / dt as f64;
                    self.speed_bps = Some(match self.speed_bps {
                        Some(prev) => prev * 0.5 + inst * 0.5,
                        None => inst,
                    });
                    self.last_sample = Some((now_ms, done));
                }
            }
        }
    }

    /// Generating reuse: real fraction + a log line only
    /// when the status text actually changes (chunk counts
    /// are part of the status strings from world.rs).
    pub fn progress_fraction(&mut self, now_ms: u64, fraction: f32, status: &str) {
        self.fraction = Some(fraction.clamp(0.0, 1.0));
        if status != self.last_status {
            self.last_status = status.to_string();
            self.log(now_ms, LineKind::Info, status.to_string());
        }
    }

    pub fn fail(&mut self, now_ms: u64, message: impl Into<String>) {
        let message = message.into();
        self.phase = Phase::Failed;
        self.fraction = None;
        self.log(now_ms, LineKind::Error, format!("ERROR: {message}"));
        if let Some(hint) = offline_hint(&message) {
            self.log(now_ms, LineKind::Warn, hint.to_string());
        }
        self.log(
            now_ms,
            LineKind::Warn,
            "tap to retry (partial download resumes if the server allows, verified cache files are reused)"
                .to_string(),
        );
        self.error = Some(message);
    }

    pub fn finish(&mut self, now_ms: u64, text: impl Into<String>) {
        self.phase = Phase::Done;
        self.fraction = Some(1.0);
        self.log(now_ms, LineKind::Ok, text);
    }

    /// Bar fill fraction, None = indeterminate (empty
    /// track, phase label only; never animated).
    pub fn bar_fraction(&self) -> Option<f32> {
        if self.phase.is_indeterminate() {
            None
        } else {
            self.fraction
        }
    }

    /// Whole percent, floored so 99.9% never claims 100.
    pub fn percent(&self) -> Option<u32> {
        self.bar_fraction()
            .map(|f| ((f.clamp(0.0, 1.0) * 100.0).floor() as u32).min(100))
    }

    /// One-line status under the bar, real numbers only.
    pub fn status_line(&self) -> String {
        match self.phase {
            Phase::JarDownload | Phase::Panorama if self.bytes_total > 0 => {
                let mut s = format!(
                    "{}  {} / {}",
                    self.phase.label(),
                    format_bytes(self.bytes_done),
                    format_bytes(self.bytes_total)
                );
                if let Some(pct) = self.percent() {
                    s.push_str(&format!("  {pct}%"));
                }
                if let Some(speed) = self.speed_bps {
                    s.push_str(&format!("  {}", format_speed(speed)));
                }
                s
            }
            Phase::Generating => {
                let mut s = self.phase.label().to_string();
                if let Some(pct) = self.percent() {
                    s.push_str(&format!("  {pct}%"));
                }
                if !self.last_status.is_empty() {
                    s.push_str(&format!("  {}", self.last_status));
                }
                s
            }
            Phase::Failed => "download failed - tap to retry".to_string(),
            phase => phase.label().to_string(),
        }
    }

    /// Latest real status text (generating screen grid
    /// stage parsing; the terminal log stays download-only).
    pub fn last_status(&self) -> &str {
        &self.last_status
    }

    /// Last `count` lines (auto-scroll to newest).
    pub fn visible_lines(&self, count: usize) -> Vec<&LogLine> {
        let skip = self.lines.len().saturating_sub(count);
        self.lines.iter().skip(skip).collect()
    }
}

/// Offline/unreachable hint for common Java network
/// exception messages; the exact error is always shown
/// above the hint, never replaced by it.
pub fn offline_hint(message: &str) -> Option<&'static str> {
    let m = message.to_ascii_lowercase();
    if m.contains("unknownhost")
        || m.contains("unable to resolve host")
        || m.contains("network is unreachable")
        || m.contains("no address associated")
        || m.contains("failed to connect")
        || m.contains("connection refused")
    {
        Some("no connection? check Wi-Fi/data, then tap to retry")
    } else if m.contains("timed out") || m.contains("timeout") {
        Some("connection timed out - check your network, then tap to retry")
    } else {
        None
    }
}

/// Decimal byte formatting (42,629,497 -> "42.6 MB",
/// matching how the JAR size is quoted to Jayson).
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec < 1_000.0 {
        format!("{:.0} B/s", bytes_per_sec.max(0.0))
    } else {
        format!("{}/s", format_bytes(bytes_per_sec.round() as u64))
    }
}

/// "[00:07.3]" elapsed stamp for log lines.
pub fn format_elapsed(elapsed_ms: u64) -> String {
    let total_tenths = elapsed_ms / 100;
    let tenths = total_tenths % 10;
    let total_secs = total_tenths / 10;
    format!("[{:02}:{:02}.{}]", total_secs / 60, total_secs % 60, tenths)
}

/// Screen layout in gui units, shared by the Android
/// renderer (both OG-asset and fallback modes) and the
/// host screenshot dump so they cannot drift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadLayout {
    pub title_y: f32,
    pub panel_x: f32,
    pub panel_y: f32,
    pub panel_w: f32,
    pub panel_h: f32,
    pub log_x: f32,
    pub log_y: f32,
    pub visible_lines: usize,
    pub max_chars: usize,
    pub bar_x: f32,
    pub bar_y: f32,
    pub bar_w: f32,
    pub bar_h: f32,
    pub status_y: f32,
    pub footer_y: f32,
}

pub fn layout(gui_w: f32, gui_h: f32) -> DownloadLayout {
    let panel_w = (gui_w - 32.0).clamp(200.0, 440.0);
    let panel_x = (gui_w - panel_w) / 2.0;
    let panel_y = 42.0;
    let panel_h = (gui_h - panel_y - 58.0).max(60.0);
    let visible_lines = (((panel_h - 16.0) / LINE_H).floor() as usize).max(1);
    let bar_w = (gui_w - 160.0).clamp(160.0, 320.0);
    DownloadLayout {
        title_y: 16.0,
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        log_x: panel_x + 8.0,
        log_y: panel_y + 8.0,
        visible_lines,
        max_chars: (((panel_w - 16.0) / CHAR_W).floor() as usize).max(8),
        bar_x: (gui_w - bar_w) / 2.0,
        bar_y: gui_h - 48.0,
        bar_w,
        bar_h: 10.0,
        status_y: gui_h - 32.0,
        footer_y: gui_h - 16.0,
    }
}

/// Wrap width for log lines: panel max_chars at the
/// widest layout is 70, minus the "[00:00.0] " stamp.
pub const WRAP_CHARS: usize = 58;

/// Word-wrap a log line to `max_chars`, hard-splitting
/// overlong tokens (paths) so nothing is hidden.
/// Continuation lines are indented two spaces.
pub fn wrap_line(text: &str, max_chars: usize) -> Vec<String> {
    if text.chars().count() <= max_chars {
        return vec![text.to_string()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split(' ') {
        let mut word = word.to_string();
        loop {
            let sep = if cur.is_empty() || cur == "  " { 0 } else { 1 };
            if cur.chars().count() + sep + word.chars().count() <= max_chars {
                if sep == 1 {
                    cur.push(' ');
                }
                cur.push_str(&word);
                break;
            }
            let room = max_chars.saturating_sub(cur.chars().count() + sep);
            if room >= 8 {
                if sep == 1 {
                    cur.push(' ');
                }
                cur.extend(word.chars().take(room));
                word = word.chars().skip(room).collect();
            }
            out.push(std::mem::take(&mut cur));
            cur = "  ".to_string();
            if word.is_empty() {
                break;
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// Truncate a log line to the panel width (char count;
/// the timestamp prefix is added by the renderer).
pub fn truncate_line(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(3)).collect();
    out.push_str("...");
    out
}

/// Procedural dirt-brown fallback tile (16x16 RGBA),
/// used ONLY until OG menu_background/dirt textures are
/// available locally. Deterministic hash speckle in
/// dirt-like browns; the renderer darkens it with the
/// same 0.55 tint as the OG menu background. This is
/// own generated pixels, never claimed as OG dirt.
pub fn procedural_dirt_rgba() -> (u32, u32, Vec<u8>) {
    const PALETTE: [[u8; 3]; 6] = [
        [134, 96, 67],
        [121, 85, 58],
        [149, 109, 77],
        [104, 72, 49],
        [160, 120, 84],
        [92, 63, 42],
    ];
    let mut rgba = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u32 {
        for x in 0..16u32 {
            // xorshift-ish integer hash, stable per texel.
            let mut h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263))
                .wrapping_add(0x9E37_79B9);
            h ^= h >> 13;
            h = h.wrapping_mul(1_274_126_177);
            h ^= h >> 16;
            let idx = match h % 16 {
                0..=4 => 0,
                5..=8 => 1,
                9..=11 => 2,
                12..=13 => 3,
                14 => 4,
                _ => 5,
            };
            rgba.extend_from_slice(&PALETTE[idx]);
            rgba.push(255);
        }
    }
    (16, 16, rgba)
}

/// Own 5x7 monospace bitmap font for the pre-download
/// fallback (no OG font exists on device yet). Rows are
/// 5 bits, MSB = leftmost pixel. Unknown chars use '?'.
#[rustfmt::skip]
pub fn tiny_glyph(ch: char) -> [u8; 7] {
    match ch {
        ' ' => [0,0,0,0,0,0,0],
        '!' => [0b00100,0b00100,0b00100,0b00100,0b00100,0,0b00100],
        '"' => [0b01010,0b01010,0b01010,0,0,0,0],
        '#' => [0b01010,0b01010,0b11111,0b01010,0b11111,0b01010,0b01010],
        '$' => [0b00100,0b01111,0b10100,0b01110,0b00101,0b11110,0b00100],
        '%' => [0b11001,0b11010,0b00010,0b00100,0b01000,0b01011,0b10011],
        '&' => [0b01100,0b10010,0b10100,0b01000,0b10101,0b10010,0b01101],
        '\'' => [0b00100,0b00100,0b01000,0,0,0,0],
        '(' => [0b00010,0b00100,0b01000,0b01000,0b01000,0b00100,0b00010],
        ')' => [0b01000,0b00100,0b00010,0b00010,0b00010,0b00100,0b01000],
        '*' => [0,0b00100,0b10101,0b01110,0b10101,0b00100,0],
        '+' => [0,0b00100,0b00100,0b01110,0b00100,0b00100,0],
        ',' => [0,0,0,0,0,0b00100,0b01000],
        '-' => [0,0,0,0b01110,0,0,0],
        '.' => [0,0,0,0,0,0,0b00100],
        '/' => [0b00001,0b00010,0b00010,0b00100,0b01000,0b01000,0b10000],
        '0' => [0b01110,0b10001,0b10011,0b10101,0b11001,0b10001,0b01110],
        '1' => [0b00100,0b01100,0b00100,0b00100,0b00100,0b00100,0b01110],
        '2' => [0b01110,0b10001,0b00001,0b00010,0b00100,0b01000,0b11111],
        '3' => [0b01110,0b10001,0b00001,0b00110,0b00001,0b10001,0b01110],
        '4' => [0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],
        '5' => [0b11111,0b10000,0b11110,0b00001,0b00001,0b10001,0b01110],
        '6' => [0b00110,0b01000,0b10000,0b11110,0b10001,0b10001,0b01110],
        '7' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b01000,0b01000],
        '8' => [0b01110,0b10001,0b10001,0b01110,0b10001,0b10001,0b01110],
        '9' => [0b01110,0b10001,0b10001,0b01111,0b00001,0b00010,0b01100],
        ':' => [0,0b00100,0,0,0,0b00100,0],
        ';' => [0,0b00100,0,0,0,0b00100,0b01000],
        '<' => [0b00010,0b00100,0b01000,0b10000,0b01000,0b00100,0b00010],
        '=' => [0,0,0b11111,0,0b11111,0,0],
        '>' => [0b01000,0b00100,0b00010,0b00001,0b00010,0b00100,0b01000],
        '?' => [0b01110,0b10001,0b00001,0b00110,0b00100,0,0b00100],
        '@' => [0b01110,0b10001,0b10111,0b10101,0b10110,0b10000,0b01110],
        'A' => [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'B' => [0b11110,0b10001,0b10001,0b11110,0b10001,0b10001,0b11110],
        'C' => [0b01110,0b10001,0b10000,0b10000,0b10000,0b10001,0b01110],
        'D' => [0b11100,0b10010,0b10001,0b10001,0b10001,0b10010,0b11100],
        'E' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
        'F' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b10000],
        'G' => [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01111],
        'H' => [0b10001,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'I' => [0b01110,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'J' => [0b00111,0b00010,0b00010,0b00010,0b00010,0b10010,0b01100],
        'K' => [0b10001,0b10010,0b10100,0b11000,0b10100,0b10010,0b10001],
        'L' => [0b10000,0b10000,0b10000,0b10000,0b10000,0b10000,0b11111],
        'M' => [0b10001,0b11011,0b10101,0b10101,0b10001,0b10001,0b10001],
        'N' => [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001],
        'O' => [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'P' => [0b11110,0b10001,0b10001,0b11110,0b10000,0b10000,0b10000],
        'Q' => [0b01110,0b10001,0b10001,0b10001,0b10101,0b10010,0b01101],
        'R' => [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
        'S' => [0b01111,0b10000,0b10000,0b01110,0b00001,0b00001,0b11110],
        'T' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        'U' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'V' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        'W' => [0b10001,0b10001,0b10001,0b10101,0b10101,0b10101,0b01010],
        'X' => [0b10001,0b01010,0b00100,0b00100,0b00100,0b01010,0b10001],
        'Y' => [0b10001,0b10001,0b01010,0b00100,0b00100,0b00100,0b00100],
        'Z' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b10000,0b11111],
        '[' => [0b01110,0b01000,0b01000,0b01000,0b01000,0b01000,0b01110],
        '\\' => [0b10000,0b10000,0b01000,0b00100,0b00010,0b00010,0b00001],
        ']' => [0b01110,0b00010,0b00010,0b00010,0b00010,0b00010,0b01110],
        '^' => [0b00100,0b01010,0b10001,0,0,0,0],
        '_' => [0,0,0,0,0,0,0b11111],
        '`' => [0b01000,0b00100,0b00010,0,0,0,0],
        'a' => [0,0,0b01110,0b00001,0b01111,0b10001,0b01111],
        'b' => [0b10000,0b10000,0b10110,0b11001,0b10001,0b10001,0b11110],
        'c' => [0,0,0b01110,0b10000,0b10000,0b10001,0b01110],
        'd' => [0b00001,0b00001,0b01101,0b10011,0b10001,0b10001,0b01111],
        'e' => [0,0,0b01110,0b10001,0b11111,0b10000,0b01110],
        'f' => [0b00110,0b01001,0b01000,0b11110,0b01000,0b01000,0b01000],
        'g' => [0,0,0b01110,0b10001,0b01111,0b00001,0b00110],
        'h' => [0b10000,0b10000,0b10110,0b11001,0b10001,0b10001,0b10001],
        'i' => [0b00100,0,0b01100,0b00100,0b00100,0b00100,0b01110],
        'j' => [0b00010,0,0b00110,0b00010,0b00010,0b10010,0b01100],
        'k' => [0b10000,0b10000,0b10010,0b10100,0b11000,0b10100,0b10010],
        'l' => [0b01100,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'm' => [0,0,0b11010,0b10101,0b10101,0b10101,0b10101],
        'n' => [0,0,0b10110,0b11001,0b10001,0b10001,0b10001],
        'o' => [0,0,0b01110,0b10001,0b10001,0b10001,0b01110],
        'p' => [0,0,0b11110,0b10001,0b11110,0b10000,0b10000],
        'q' => [0,0,0b01101,0b10011,0b01111,0b00001,0b00001],
        'r' => [0,0,0b10110,0b11001,0b10000,0b10000,0b10000],
        's' => [0,0,0b01111,0b10000,0b01110,0b00001,0b11110],
        't' => [0b01000,0b01000,0b11100,0b01000,0b01000,0b01001,0b00110],
        'u' => [0,0,0b10001,0b10001,0b10001,0b10011,0b01101],
        'v' => [0,0,0b10001,0b10001,0b10001,0b01010,0b00100],
        'w' => [0,0,0b10001,0b10101,0b10101,0b10101,0b01010],
        'x' => [0,0,0b10001,0b01010,0b00100,0b01010,0b10001],
        'y' => [0,0,0b10001,0b10001,0b01111,0b00001,0b01110],
        'z' => [0,0,0b11111,0b00010,0b00100,0b01000,0b11111],
        '{' => [0b00010,0b00100,0b00100,0b01100,0b00100,0b00100,0b00010],
        '|' => [0b00100,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        '}' => [0b01000,0b00100,0b00100,0b00110,0b00100,0b00100,0b01000],
        '~' => [0,0,0b01001,0b10110,0,0,0],
        _ => tiny_glyph('?'),
    }
}

/// Tiny-font atlas: 16x6 cells of 8x8 (chars 32..=127),
/// glyph at cell offset (1,0), white with alpha mask.
pub fn tiny_font_atlas() -> (u32, u32, Vec<u8>) {
    let (w, h) = (128u32, 48u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for code in 32u32..=127 {
        let ch = char::from_u32(code).unwrap_or('?');
        let cell = code - 32;
        let (cx, cy) = ((cell % 16) * 8, (cell / 16) * 8);
        let glyph = tiny_glyph(ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5u32 {
                if bits & (1 << (4 - col)) != 0 {
                    let idx = (((cy + row as u32) * w + cx + 1 + col) * 4) as usize;
                    rgba[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }
    (w, h, rgba)
}

/// Atlas cell (col,row) for a char in tiny_font_atlas.
pub fn tiny_cell(ch: char) -> (u32, u32) {
    let code = if (32..=127).contains(&(ch as u32)) {
        ch as u32
    } else {
        '?' as u32
    };
    let cell = code - 32;
    (cell % 16, cell / 16)
}
