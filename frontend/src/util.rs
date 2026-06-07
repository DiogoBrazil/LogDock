//! Small helpers ported from the old `lib/utils.ts`: base path resolution,
//! container color coding, log-level badge colors, clipboard and export.

use logdock_shared::LogEntry;
use wasm_bindgen::JsCast;

/// Public base path, baked at build time (analogous to the old `VITE_BASE_PATH`).
/// Must be given without a trailing slash, e.g. `/logdock`. Empty means root.
pub const BASE: &str = match option_env!("APP_BASE_PATH") {
    Some(s) => s,
    None => "",
};

const CONTAINER_COLORS: [&str; 10] = [
    "#3b82f6", // blue-500
    "#22c55e", // green-500
    "#a855f7", // purple-500
    "#f97316", // orange-500
    "#ec4899", // pink-500
    "#06b6d4", // cyan-500
    "#eab308", // yellow-500
    "#ef4444", // red-500
    "#14b8a6", // teal-500
    "#6366f1", // indigo-500
];

fn hash_string(s: &str) -> u32 {
    let mut hash: i32 = 0;
    for b in s.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as i32);
    }
    hash.unsigned_abs()
}

/// Deterministic color for a container id (matches the TS hash).
pub fn container_color(container_id: &str) -> &'static str {
    CONTAINER_COLORS[(hash_string(container_id) % CONTAINER_COLORS.len() as u32) as usize]
}

/// Tailwind background class for a log-level badge.
pub fn level_badge_color(level: &str) -> &'static str {
    match level.to_lowercase().as_str() {
        "error" | "fatal" | "critical" => "bg-red-600",
        "warn" | "warning" => "bg-yellow-600",
        "info" => "bg-blue-600",
        "debug" | "trace" => "bg-gray-600",
        _ => "bg-gray-500",
    }
}

/// Copy text to the clipboard (best-effort, fire-and-forget).
pub fn copy_to_clipboard(text: &str) {
    if let Some(win) = web_sys::window() {
        let clipboard = win.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}

/// Trigger a browser download of `content` as `filename`.
pub fn download_file(content: &str, filename: &str, mime: &str) {
    use wasm_bindgen::JsValue;

    let win = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let document = match win.document() {
        Some(d) => d,
        None => return,
    };

    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = match web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) {
        Ok(b) => b,
        Err(_) => return,
    };
    let url = match web_sys::Url::create_object_url_with_blob(&blob) {
        Ok(u) => u,
        Err(_) => return,
    };

    if let Ok(anchor) = document.create_element("a") {
        let anchor: web_sys::HtmlAnchorElement = anchor.unchecked_into();
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Serialize logs to a TXT or JSON string for export.
pub fn export_logs(logs: &[LogEntry], format: &str) -> String {
    if format == "json" {
        serde_json::to_string_pretty(logs).unwrap_or_default()
    } else {
        logs.iter()
            .map(|l| {
                format!(
                    "[{}] [{}] [{}] {}",
                    l.timestamp.to_rfc3339(),
                    l.container_name,
                    l.stream,
                    l.raw
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
