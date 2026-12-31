//! Diagnostics/logging foundation (B5, master prompt §15/§18/§19,
//! Phase 1.5). Cross-cutting platform code: no game rules, zero external
//! dependencies (DECISIONS.md B5).
//!
//! Design:
//! - [`Level`] Error/Warn/Info/Debug/Trace with a global atomic maximum
//!   filter (default Info). Macros check the filter before evaluating
//!   their format arguments, so a disabled `log_debug!` costs one atomic
//!   load and never formats.
//! - Every record carries a caller-supplied target tag (e.g.
//!   `"android.shell"`, `"assets"`, `"panic"`) so logcat/stderr output is
//!   attributable to a subsystem without a registry of invented names.
//! - Sink abstraction ([`Sink`]): stderr on host, Android logcat via the
//!   existing `liblog` FFI under `cfg(target_os = "android")`, and a
//!   [`MemorySink`] for tests/diagnostics capture. A custom sink can be
//!   installed with [`set_sink`]; `None` restores the platform default.
//! - Optional monotonic timestamp (`+123ms` since first use) toggled by
//!   [`set_include_timestamp`]; monotonic, never wall-clock, so ordering
//!   claims are safe.
//! - Panic hook ([`install_panic_hook`]): captures payload + location +
//!   thread, logs it at Error under target `panic`, keeps it as
//!   [`last_panic`], and optionally writes a last-panic record file at a
//!   configurable path ([`set_panic_record_path`]). The previous hook is
//!   chained by default. On Android no record path is known until the
//!   app cache dir is wired (Milestone C), so the hook is installed with
//!   `None` there and the record reaches logcat only — stated honestly,
//!   not faked as a crash file.
//!
//! This is a foundation, not the original client's logging system: the
//! mirrored `net/minecraft` logging classes port in their own phase
//! tasks above this layer. Phase 1.5 therefore stays PARTIALLY_COMPLETE
//! (no log file rotation, no crash upload, no device logcat evidence
//! yet — see PORT_STATUS.md).

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock, RwLock};
use std::time::Instant;

/// Severity, most severe first. A record is emitted when its level is
/// at or above (numerically `<=`) the global maximum filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Level {
    Error = 0,
    Warn = 1,
    Info = 2,
    Debug = 3,
    Trace = 4,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
            Level::Trace => "TRACE",
        }
    }

    fn from_u8(value: u8) -> Level {
        match value {
            0 => Level::Error,
            1 => Level::Warn,
            3 => Level::Debug,
            4 => Level::Trace,
            _ => Level::Info,
        }
    }

    /// Android `android_LogPriority` value for logcat.
    #[cfg(target_os = "android")]
    fn android_priority(self) -> std::ffi::c_int {
        match self {
            Level::Error => 6, // ANDROID_LOG_ERROR
            Level::Warn => 5,  // ANDROID_LOG_WARN
            Level::Info => 4,  // ANDROID_LOG_INFO
            Level::Debug => 3, // ANDROID_LOG_DEBUG
            Level::Trace => 2, // ANDROID_LOG_VERBOSE
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One formatted log record handed to a [`Sink`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub target: String,
    pub message: String,
    /// Milliseconds since the monotonic origin (first log use), when
    /// timestamps are enabled; `None` when disabled.
    pub timestamp_millis: Option<u64>,
}

/// Destination for log records. Implementations must not panic: a
/// panicking sink is caught at the call site so logging can never take
/// down the caller (or recurse through the panic hook).
pub trait Sink: Send + Sync {
    fn write_record(&self, record: &Record);
}

/// Host default: one line per record on stderr.
pub struct StderrSink;

impl Sink for StderrSink {
    fn write_record(&self, record: &Record) {
        eprintln!("{}", format_record(record));
    }
}

/// In-memory capture sink for tests and diagnostics snapshots. Clones
/// share the same buffer.
#[derive(Debug, Clone, Default)]
pub struct MemorySink {
    lines: Arc<Mutex<Vec<String>>>,
}

impl MemorySink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn clear(&self) {
        self.lines.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

impl Sink for MemorySink {
    fn write_record(&self, record: &Record) {
        self.lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(format_record(record));
    }
}

/// Android default: logcat via `liblog` (already linked for the B3
/// shell; the FFI now lives here only). Tag is `McRust/<target>` so
/// `adb logcat -s McRust` style filtering still finds every record.
#[cfg(target_os = "android")]
pub struct AndroidLogSink;

#[cfg(target_os = "android")]
impl Sink for AndroidLogSink {
    fn write_record(&self, record: &Record) {
        use std::ffi::{c_char, c_int, CString};
        #[link(name = "log")]
        extern "C" {
            fn __android_log_print(
                prio: c_int,
                tag: *const c_char,
                fmt: *const c_char,
                ...
            ) -> c_int;
        }
        // NUL bytes cannot cross the C boundary; replace rather than drop
        // the whole record.
        let tag = CString::new(format!("McRust/{}", record.target.replace('\0', "?")))
            .unwrap_or_else(|_| c"McRust".to_owned());
        let message = CString::new(format_record(record).replace('\0', "?"))
            .unwrap_or_else(|_| c"<unprintable log record>".to_owned());
        // SAFETY: both pointers are valid NUL-terminated strings for the
        // duration of the call; "%s" consumes exactly one argument.
        unsafe {
            __android_log_print(
                record.level.android_priority(),
                tag.as_ptr(),
                c"%s".as_ptr(),
                message.as_ptr(),
            );
        }
    }
}

static MAX_LEVEL: AtomicU8 = AtomicU8::new(Level::Info as u8);
static INCLUDE_TIMESTAMP: AtomicBool = AtomicBool::new(true);
static CUSTOM_SINK: RwLock<Option<Arc<dyn Sink>>> = RwLock::new(None);
static ORIGIN: OnceLock<Instant> = OnceLock::new();

/// Set the global maximum level emitted (default [`Level::Info`]).
pub fn set_max_level(level: Level) {
    MAX_LEVEL.store(level as u8, Ordering::Relaxed);
}

pub fn max_level() -> Level {
    Level::from_u8(MAX_LEVEL.load(Ordering::Relaxed))
}

/// Whether `level` passes the global filter right now.
pub fn enabled(level: Level) -> bool {
    (level as u8) <= MAX_LEVEL.load(Ordering::Relaxed)
}

/// Enable/disable the monotonic `+Nms` timestamp prefix (default on).
pub fn set_include_timestamp(include: bool) {
    INCLUDE_TIMESTAMP.store(include, Ordering::Relaxed);
}

pub fn include_timestamp() -> bool {
    INCLUDE_TIMESTAMP.load(Ordering::Relaxed)
}

/// Milliseconds since the monotonic origin (first call). Never goes
/// backwards; not a wall clock and carries no date meaning.
pub fn monotonic_millis() -> u64 {
    let origin = ORIGIN.get_or_init(Instant::now);
    origin.elapsed().as_millis() as u64
}

/// Install a custom sink, or `None` to restore the platform default
/// (stderr on host, logcat on Android).
pub fn set_sink(sink: Option<Arc<dyn Sink>>) {
    *CUSTOM_SINK.write().unwrap_or_else(|e| e.into_inner()) = sink;
}

fn current_sink() -> Arc<dyn Sink> {
    if let Some(sink) = CUSTOM_SINK
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        return Arc::clone(sink);
    }
    #[cfg(target_os = "android")]
    {
        Arc::new(AndroidLogSink)
    }
    #[cfg(not(target_os = "android"))]
    {
        Arc::new(StderrSink)
    }
}

/// Canonical one-line rendering: `[+123ms] INFO target: message`, with
/// the timestamp bracket omitted when timestamps are disabled/absent.
pub fn format_record(record: &Record) -> String {
    match record.timestamp_millis {
        Some(millis) => format!(
            "[+{}ms] {} {}: {}",
            millis,
            record.level.as_str(),
            record.target,
            record.message
        ),
        None => format!(
            "{} {}: {}",
            record.level.as_str(),
            record.target,
            record.message
        ),
    }
}

/// Emit one record if it passes the filter. Prefer the `log_*` macros,
/// which skip evaluating format arguments for disabled levels.
pub fn log(level: Level, target: &str, args: fmt::Arguments<'_>) {
    if !enabled(level) {
        return;
    }
    let record = Record {
        level,
        target: target.to_string(),
        message: args.to_string(),
        timestamp_millis: include_timestamp().then(monotonic_millis),
    };
    let sink = current_sink();
    // A broken sink must never crash the caller or recurse via the
    // panic hook; swallow sink panics deliberately.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sink.write_record(&record);
    }));
}

/// `log!(Level::Info, "target", "fmt {}", value)` — generic form.
#[macro_export]
macro_rules! log {
    ($level:expr, $target:expr, $($arg:tt)*) => {
        if $crate::platform::log::enabled($level) {
            $crate::platform::log::log($level, $target, format_args!($($arg)*));
        }
    };
}

/// `log_error!("target", "fmt {}", value)` and siblings. Arguments are
/// only evaluated when the level passes the global filter.
#[macro_export]
macro_rules! log_error {
    ($target:expr, $($arg:tt)*) => {
        $crate::log!($crate::platform::log::Level::Error, $target, $($arg)*)
    };
}

#[macro_export]
macro_rules! log_warn {
    ($target:expr, $($arg:tt)*) => {
        $crate::log!($crate::platform::log::Level::Warn, $target, $($arg)*)
    };
}

#[macro_export]
macro_rules! log_info {
    ($target:expr, $($arg:tt)*) => {
        $crate::log!($crate::platform::log::Level::Info, $target, $($arg)*)
    };
}

#[macro_export]
macro_rules! log_debug {
    ($target:expr, $($arg:tt)*) => {
        $crate::log!($crate::platform::log::Level::Debug, $target, $($arg)*)
    };
}

#[macro_export]
macro_rules! log_trace {
    ($target:expr, $($arg:tt)*) => {
        $crate::log!($crate::platform::log::Level::Trace, $target, $($arg)*)
    };
}

// ---------------------------------------------------------------------
// Panic / crash record foundation
// ---------------------------------------------------------------------

/// What the panic hook captured. Kept in memory as [`last_panic`] and,
/// when a record path is configured, written to that file (overwritten
/// each panic: it is a *last*-panic record, not a crash archive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicRecord {
    pub payload: String,
    /// `file:line:column` of the panic site, when known.
    pub location: Option<String>,
    pub thread: String,
    pub timestamp_millis: u64,
}

impl PanicRecord {
    pub fn render(&self) -> String {
        format!(
            "McRust panic record\ntimestamp_millis_monotonic: {}\nthread: {}\nlocation: {}\npayload: {}\n",
            self.timestamp_millis,
            self.thread,
            self.location.as_deref().unwrap_or("<unknown>"),
            self.payload
        )
    }
}

static PANIC_HOOK_INSTALLED: Once = Once::new();
static PANIC_RECORD_PATH: RwLock<Option<PathBuf>> = RwLock::new(None);
static LAST_PANIC: RwLock<Option<PanicRecord>> = RwLock::new(None);

/// Configure (or clear) the last-panic record file path. Parent
/// directories are created on write. Host harness wires this from
/// `MCRUST_PANIC_LOG`; Android passes `None` until its cache dir is
/// wired in Milestone C.
pub fn set_panic_record_path(path: Option<PathBuf>) {
    *PANIC_RECORD_PATH.write().unwrap_or_else(|e| e.into_inner()) = path;
}

pub fn panic_record_path() -> Option<PathBuf> {
    PANIC_RECORD_PATH
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The most recent panic captured by the hook (or [`record_panic`]).
pub fn last_panic() -> Option<PanicRecord> {
    LAST_PANIC.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Record one panic: store as last panic, log at Error, and write the
/// record file when a path is configured. This is the hook's core,
/// factored out so tests can exercise it without global-hook ordering
/// hazards. File errors are logged, never panicked on — the process is
/// already unwinding.
pub fn record_panic(payload: String, location: Option<String>, thread: String) -> PanicRecord {
    let record = PanicRecord {
        payload,
        location,
        thread,
        timestamp_millis: monotonic_millis(),
    };
    *LAST_PANIC.write().unwrap_or_else(|e| e.into_inner()) = Some(record.clone());
    // Bypass the level filter: a panic record is never filtered out.
    let sink = current_sink();
    let log_record = Record {
        level: Level::Error,
        target: "panic".to_string(),
        message: format!(
            "thread '{}' panicked at {}: {}",
            record.thread,
            record.location.as_deref().unwrap_or("<unknown>"),
            record.payload
        ),
        timestamp_millis: include_timestamp().then_some(record.timestamp_millis),
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sink.write_record(&log_record);
    }));
    if let Some(path) = panic_record_path() {
        let write = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            std::fs::write(&path, record.render())
        })();
        if let Err(error) = write {
            let sink = current_sink();
            let failure = Record {
                level: Level::Error,
                target: "panic".to_string(),
                message: format!(
                    "failed to write panic record to {}: {error}",
                    path.display()
                ),
                timestamp_millis: include_timestamp().then(monotonic_millis),
            };
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sink.write_record(&failure);
            }));
        }
    }
    record
}

/// Install the panic hook once, chaining the previous hook. Later calls
/// only update the record path and return `false`. Returns `true` when
/// this call installed the hook.
pub fn install_panic_hook(record_path: Option<PathBuf>) -> bool {
    install_panic_hook_with_options(record_path, true)
}

/// As [`install_panic_hook`], with explicit control over chaining the
/// previous hook (tests disable chaining to keep output clean; real
/// entry points chain so default panic reporting is preserved).
pub fn install_panic_hook_with_options(record_path: Option<PathBuf>, chain_previous: bool) -> bool {
    set_panic_record_path(record_path);
    let mut installed = false;
    PANIC_HOOK_INSTALLED.call_once(|| {
        installed = true;
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let payload = if let Some(text) = info.payload().downcast_ref::<&str>() {
                (*text).to_string()
            } else if let Some(text) = info.payload().downcast_ref::<String>() {
                text.clone()
            } else {
                "<non-string panic payload>".to_string()
            };
            let location = info
                .location()
                .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()));
            let thread = std::thread::current()
                .name()
                .unwrap_or("<unnamed>")
                .to_string();
            // The hook itself must never panic.
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                record_panic(payload, location, thread);
            }));
            if chain_previous {
                previous(info);
            }
        }));
    });
    installed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;

    /// Global filter/sink/hook state is process-wide; serialize every
    /// test that touches it so parallel test threads cannot interleave.
    static TEST_LOCK: StdMutex<()> = StdMutex::new(());

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Restore defaults after each test, whatever it changed.
    fn reset() {
        set_max_level(Level::Info);
        set_include_timestamp(true);
        set_sink(None);
        set_panic_record_path(None);
    }

    #[test]
    fn level_ordering_and_names() {
        assert!(Level::Error < Level::Warn);
        assert!(Level::Warn < Level::Info);
        assert!(Level::Info < Level::Debug);
        assert!(Level::Debug < Level::Trace);
        assert_eq!(Level::Error.as_str(), "ERROR");
        assert_eq!(format!("{}", Level::Trace), "TRACE");
    }

    #[test]
    fn filter_gates_levels_and_macro_skips_evaluation() {
        let _guard = lock();
        reset();
        let sink = MemorySink::new();
        set_sink(Some(Arc::new(sink.clone())));
        set_include_timestamp(false);
        set_max_level(Level::Warn);
        assert!(enabled(Level::Error));
        assert!(enabled(Level::Warn));
        assert!(!enabled(Level::Info));
        crate::log_error!("test", "boom {}", 1);
        crate::log_info!("test", "hidden");
        // A disabled macro must not evaluate its arguments.
        let mut evaluated = false;
        crate::log_debug!("test", "{}", {
            evaluated = true;
            "x"
        });
        assert!(!evaluated, "disabled log_debug! evaluated its arguments");
        assert_eq!(sink.lines(), vec!["ERROR test: boom 1".to_string()]);
        set_max_level(Level::Trace);
        crate::log_trace!("test", "now visible");
        assert_eq!(sink.lines().len(), 2);
        reset();
    }

    #[test]
    fn formatting_with_and_without_timestamp() {
        let plain = Record {
            level: Level::Info,
            target: "assets".to_string(),
            message: "index 36 verified".to_string(),
            timestamp_millis: None,
        };
        assert_eq!(format_record(&plain), "INFO assets: index 36 verified");
        let stamped = Record {
            timestamp_millis: Some(1234),
            ..plain
        };
        assert_eq!(
            format_record(&stamped),
            "[+1234ms] INFO assets: index 36 verified"
        );
    }

    #[test]
    fn sink_capture_and_timestamp_prefix() {
        let _guard = lock();
        reset();
        let sink = MemorySink::new();
        set_sink(Some(Arc::new(sink.clone())));
        crate::log_warn!("shell", "surface {}x{}", 800, 600);
        let lines = sink.lines();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("[+"), "{}", lines[0]);
        assert!(
            lines[0].contains("ms] WARN shell: surface 800x600"),
            "{}",
            lines[0]
        );
        sink.clear();
        assert!(sink.lines().is_empty());
        reset();
    }

    #[test]
    fn monotonic_millis_never_goes_backwards() {
        let first = monotonic_millis();
        let second = monotonic_millis();
        assert!(second >= first);
    }

    #[test]
    fn panic_record_render_and_file_write() {
        let _guard = lock();
        reset();
        let sink = MemorySink::new();
        set_sink(Some(Arc::new(sink.clone())));
        set_include_timestamp(false);
        let dir = std::env::temp_dir().join(format!("mcrust-b5-panic-{}", std::process::id()));
        let path = dir.join("nested").join("last-panic.txt");
        set_panic_record_path(Some(path.clone()));
        let record = record_panic(
            "synthetic failure".to_string(),
            Some("src/platform/log.rs:1:1".to_string()),
            "test-thread".to_string(),
        );
        assert_eq!(last_panic(), Some(record.clone()));
        let written = std::fs::read_to_string(&path).expect("panic record file written");
        assert_eq!(written, record.render());
        assert!(written.contains("payload: synthetic failure"));
        assert!(written.contains("location: src/platform/log.rs:1:1"));
        assert_eq!(
            sink.lines(),
            vec!["ERROR panic: thread 'test-thread' panicked at \
                 src/platform/log.rs:1:1: synthetic failure"
                .to_string()]
        );
        let _ = std::fs::remove_dir_all(&dir);
        reset();
    }

    #[test]
    fn panic_hook_captures_real_panic() {
        let _guard = lock();
        reset();
        let sink = MemorySink::new();
        set_sink(Some(Arc::new(sink.clone())));
        set_include_timestamp(false);
        let dir = std::env::temp_dir().join(format!("mcrust-b5-hook-{}", std::process::id()));
        let path = dir.join("last-panic.txt");
        // First install in this process wins; chaining off keeps the
        // test output clean. Later calls only move the record path.
        install_panic_hook_with_options(Some(path.clone()), false);
        set_panic_record_path(Some(path.clone()));
        let result = std::panic::catch_unwind(|| panic!("b5 hook probe {}", 42));
        assert!(result.is_err());
        let record = last_panic().expect("hook captured the panic");
        assert_eq!(record.payload, "b5 hook probe 42");
        assert!(
            record
                .location
                .as_deref()
                .is_some_and(|loc| loc.contains("log.rs")),
            "location: {:?}",
            record.location
        );
        let written = std::fs::read_to_string(&path).expect("hook wrote record file");
        assert!(written.contains("payload: b5 hook probe 42"));
        assert!(sink
            .lines()
            .iter()
            .any(|line| line.contains("ERROR panic:") && line.contains("b5 hook probe 42")));
        let _ = std::fs::remove_dir_all(&dir);
        reset();
    }
}
