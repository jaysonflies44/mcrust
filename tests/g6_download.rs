//! G6 download-screen state machine tests: real-event
//! log, byte progress/speed, indeterminate honesty,
//! error/retry, formatting, layout, fallback assets.

use mcrust::platform::download::{
    format_bytes, format_elapsed, format_speed, layout, offline_hint, procedural_dirt_rgba,
    tiny_cell, tiny_font_atlas, tiny_glyph, truncate_line, LineKind, Phase, ProgressLog,
    MAX_LOG_LINES,
};

const JAR_SIZE: u64 = 42_629_497;

#[test]
fn byte_and_speed_formatting() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(626_816), "626.8 KB");
    assert_eq!(format_bytes(JAR_SIZE), "42.6 MB");
    assert_eq!(format_bytes(485_408_223), "485.4 MB");
    assert_eq!(format_bytes(1_500_000_000), "1.50 GB");
    assert_eq!(format_speed(512.0), "512 B/s");
    assert_eq!(format_speed(2_400_000.0), "2.4 MB/s");
    assert_eq!(format_elapsed(0), "[00:00.0]");
    assert_eq!(format_elapsed(7_340), "[00:07.3]");
    assert_eq!(format_elapsed(125_000), "[02:05.0]");
}

#[test]
fn download_progress_percent_speed_status() {
    let mut log = ProgressLog::new("Downloading game data");
    log.begin_attempt(1_000);
    log.set_phase(
        1_000,
        Phase::JarDownload,
        "downloading official client JAR...",
    );
    // First sample: speed honestly unknown.
    log.progress_bytes(1_000, 0, JAR_SIZE);
    assert_eq!(log.speed_bps, None);
    assert_eq!(log.percent(), Some(0));
    // 2.4 MB in 1 s.
    log.progress_bytes(2_000, 2_400_000, JAR_SIZE);
    let speed = log.speed_bps.expect("speed after second sample");
    assert!((speed - 2_400_000.0).abs() < 1.0);
    log.progress_bytes(8_000, 18_300_000, JAR_SIZE);
    assert_eq!(log.percent(), Some(42)); // floored, not 43
    let status = log.status_line();
    assert!(status.contains("18.3 MB / 42.6 MB"), "{status}");
    assert!(status.contains("42%"), "{status}");
    assert!(status.contains("MB/s"), "{status}");
    // Over-report clamps to total, 100 only at complete.
    log.progress_bytes(9_000, JAR_SIZE + 5, JAR_SIZE);
    assert_eq!(log.bytes_done, JAR_SIZE);
    assert_eq!(log.percent(), Some(100));
}

#[test]
fn indeterminate_phases_have_no_fake_bar() {
    let mut log = ProgressLog::new("Downloading game data");
    log.begin_attempt(0);
    for phase in [
        Phase::Manifest,
        Phase::Metadata,
        Phase::JarVerify,
        Phase::Extract,
        Phase::Loading,
    ] {
        log.set_phase(100, phase, phase.label());
        assert_eq!(log.bar_fraction(), None, "{phase:?}");
        assert_eq!(log.percent(), None, "{phase:?}");
        assert_eq!(log.status_line(), phase.label());
    }
    // Even stale byte counts must not fill the bar in an
    // indeterminate phase.
    log.set_phase(200, Phase::JarDownload, "downloading");
    log.progress_bytes(200, JAR_SIZE / 2, JAR_SIZE);
    assert!(log.bar_fraction().is_some());
    log.set_phase(300, Phase::JarVerify, "verifying");
    assert_eq!(log.bar_fraction(), None);
}

#[test]
fn log_cap_autoscroll_and_timestamps() {
    let mut log = ProgressLog::new("Downloading game data");
    log.begin_attempt(10_000);
    for i in 0..(MAX_LOG_LINES + 50) {
        log.log(10_000 + i as u64 * 100, LineKind::Info, format!("line {i}"));
    }
    assert_eq!(log.lines.len(), MAX_LOG_LINES);
    let visible = log.visible_lines(15);
    assert_eq!(visible.len(), 15);
    assert_eq!(visible[14].text, format!("line {}", MAX_LOG_LINES + 49));
    assert_eq!(visible[0].elapsed_ms, 23_500);
}

#[test]
fn error_state_offline_hint_and_retry_reset() {
    let mut log = ProgressLog::new("Downloading game data");
    log.begin_attempt(0);
    log.set_phase(0, Phase::JarDownload, "downloading");
    log.progress_bytes(0, 10_000_000, JAR_SIZE);
    log.fail(
        5_000,
        "UnknownHostException: Unable to resolve host \"piston-meta.mojang.com\"",
    );
    assert_eq!(log.phase, Phase::Failed);
    assert_eq!(log.bar_fraction(), None);
    assert!(log.status_line().contains("tap to retry"));
    let texts: Vec<&str> = log.lines.iter().map(|l| l.text.as_str()).collect();
    assert!(
        texts.iter().any(|t| t.starts_with("ERROR: UnknownHost")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|t| t.contains("no connection?")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|t| t.contains("tap to retry")),
        "{texts:?}"
    );
    assert!(offline_hint("SocketTimeoutException: Read timed out").is_some());
    assert_eq!(offline_hint("HTTP 404 for x"), None);
    // Retry resets progress, keeps history, counts attempt.
    let before = log.lines.len();
    log.begin_attempt(6_000);
    assert_eq!(log.attempt, 2);
    assert_eq!(log.bytes_done, 0);
    assert_eq!(log.error, None);
    assert!(log.lines.len() > before);
    assert!(log
        .lines
        .iter()
        .any(|l| l.text.contains("retrying (attempt 2)")));
}

#[test]
fn generating_reuse_logs_only_real_changes() {
    let mut log = ProgressLog::new("Generating world");
    log.begin_attempt(0);
    log.set_phase(0, Phase::Generating, "generating world from seed");
    log.progress_fraction(100, 0.1, "generating terrain chunk 3/25");
    log.progress_fraction(200, 0.12, "generating terrain chunk 3/25");
    log.progress_fraction(300, 0.2, "generating terrain chunk 6/25");
    let chunk_lines = log
        .lines
        .iter()
        .filter(|l| l.text.contains("chunk"))
        .count();
    assert_eq!(chunk_lines, 2);
    assert_eq!(log.percent(), Some(20));
    assert!(log.status_line().contains("chunk 6/25"));
    log.finish(400, "ready");
    assert_eq!(log.phase, Phase::Done);
}

#[test]
fn layout_fits_480x270_and_truncates() {
    let lay = layout(480.0, 270.0);
    assert_eq!(lay.panel_x, 20.0);
    assert_eq!(lay.panel_w, 440.0);
    assert!(lay.visible_lines >= 14, "{}", lay.visible_lines);
    assert!(lay.bar_y + lay.bar_h < lay.status_y);
    assert!(lay.status_y < lay.footer_y);
    assert!(lay.footer_y < 270.0);
    assert_eq!(truncate_line("short", 10), "short");
    assert_eq!(truncate_line("a very long log line here", 10), "a very ...");
    // Small screens still produce a sane layout.
    let small = layout(320.0, 180.0);
    assert!(small.visible_lines >= 1);
    assert!(small.panel_w <= 320.0);
}

#[test]
fn fallback_assets_are_deterministic_and_complete() {
    let (w, h, rgba) = procedural_dirt_rgba();
    assert_eq!((w, h, rgba.len()), (16, 16, 16 * 16 * 4));
    assert_eq!(rgba, procedural_dirt_rgba().2);
    // Dirt-brown: red > green > blue on average, opaque.
    let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
    for px in rgba.as_chunks::<4>().0 {
        assert_eq!(px[3], 255);
        r += px[0] as u64;
        g += px[1] as u64;
        b += px[2] as u64;
    }
    assert!(r > g && g > b, "r{r} g{g} b{b}");
    // Tiny font: every printable ASCII glyph present,
    // alphanumerics distinct, atlas sized as documented.
    let mut seen = std::collections::HashSet::new();
    for code in 33u8..=126 {
        let glyph = tiny_glyph(code as char);
        assert!(glyph.iter().any(|row| *row != 0), "empty glyph {code}");
        if (code as char).is_ascii_alphanumeric() {
            assert!(seen.insert(glyph), "duplicate glyph {}", code as char);
        }
    }
    assert_eq!(tiny_glyph(' '), [0; 7]);
    assert_eq!(tiny_glyph('\u{2603}'), tiny_glyph('?'));
    let (fw, fh, font) = tiny_font_atlas();
    assert_eq!((fw, fh, font.len()), (128, 48, 128 * 48 * 4));
    assert_eq!(tiny_cell('A'), (1, 2));
}
