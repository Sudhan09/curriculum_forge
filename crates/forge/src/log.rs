//! JSON-lines logs: the background job writes each package's lines to its log.jsonl, the MCP server to standard error.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

/// Where log lines go.
pub enum Sink {
    /// Each line to packages/ID/log.jsonl under this course folder; a line with no package goes to the stream.
    Packages(PathBuf, Mutex<Box<dyn Write + Send>>),
    /// Every line to one stream, such as standard error.
    Stream(Mutex<Box<dyn Write + Send>>),
}

/// The tracing subscriber that writes each event as one flat JSON line.
pub struct JsonLines {
    sink: Sink,
    most: Level,
}

/// The tracing level for a FORGE_LOG_LEVEL value.
fn level(name: &str) -> Level {
    match name {
        "error" => Level::ERROR,
        "warning" => Level::WARN,
        "debug" => Level::DEBUG,
        _ => Level::INFO,
    }
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::ERROR => "error",
        Level::WARN => "warning",
        Level::INFO => "info",
        Level::DEBUG => "debug",
        Level::TRACE => "trace",
    }
}

/// UTC time as 2026-11-20T07:00:03Z, from the civil-from-days rule, so no date crate is needed.
fn time_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let days = i64::try_from(secs / 86_400).unwrap_or_default();
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// The event's fields as JSON values.
struct Fields(Map<String, Value>);

impl Visit for Fields {
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0.insert(field.name().to_string(), Value::from(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0.insert(field.name().to_string(), Value::from(value));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0.insert(field.name().to_string(), Value::from(value));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_string(), Value::from(value));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0
            .insert(field.name().to_string(), Value::from(format!("{value:?}")));
    }
}

/// A package id safe to use as a folder name.
fn plain(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl JsonLines {
    /// A subscriber that writes events up to the FORGE_LOG_LEVEL value to the sink.
    pub fn new(sink: Sink, log_level: &str) -> JsonLines {
        JsonLines {
            sink,
            most: level(log_level),
        }
    }

    /// One event as its JSON line: time, level, event, module, then its own fields.
    fn line(event: &Event<'_>) -> (Option<String>, String) {
        let mut fields = Fields(Map::new());
        event.record(&mut fields);
        let mut line = fields.0;
        let metadata = event.metadata();
        line.insert("time".to_string(), Value::from(time_now()));
        line.insert(
            "level".to_string(),
            Value::from(level_name(*metadata.level())),
        );
        let module = metadata.target().split("::").next().unwrap_or_default();
        line.insert("module".to_string(), Value::from(module));
        let package = line
            .get("package")
            .and_then(Value::as_str)
            .map(str::to_string);
        (package, Value::Object(line).to_string())
    }

    fn write(stream: &Mutex<Box<dyn Write + Send>>, text: &str) {
        if let Ok(mut stream) = stream.lock() {
            let _written = writeln!(stream, "{text}");
        }
    }
}

impl Subscriber for JsonLines {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= self.most
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let (package, text) = JsonLines::line(event);
        match &self.sink {
            Sink::Packages(course, fallback) => {
                let Some(id) = package.filter(|id| plain(id)) else {
                    return JsonLines::write(fallback, &text);
                };
                let path = course.join("packages").join(id).join("log.jsonl");
                let appended = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .and_then(|mut file| writeln!(file, "{text}"));
                if appended.is_err() {
                    JsonLines::write(fallback, &text);
                }
            }
            Sink::Stream(stream) => JsonLines::write(stream, &text),
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

/// The one line a panic writes: its place, and its message's hash and size, never the message, which may quote package text.
pub fn panic_line(message: &str, place: &str) -> String {
    format!(
        "forge: a panic at {place}; message hash {}, {} bytes",
        files::FileHash::of(message.as_bytes()),
        message.len()
    )
}

/// Swaps Rust's panic hook, which prints the panic's message, for one that prints only panic_line.
pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let _written = writeln!(std::io::stderr(), "{}", panic_line(&message, &place));
    }));
}
