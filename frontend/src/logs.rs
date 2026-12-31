//! Log/filter/view state, ported from `hooks/useLogs.ts`. Holds the reactive
//! signals and derived values consumed by the dashboard, sidebar and table.

use std::collections::{BTreeMap, BTreeSet, HashMap};
// `known_keys` from the server is intentionally not stored: the sidebar derives
// the available keys (and their values) directly from the loaded logs, which is
// equivalent to the old behavior (a key with no values in the window was hidden).
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use logdock_shared::{ContainerInfo, LogEntry, WsMessage};
use serde_json::Value;
use wasm_bindgen::JsValue;

use crate::api;

pub const MAX_LOGS: usize = 5000;
pub const PAGE_SIZE: usize = 20;

// --- Enums for the toolbar selects ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeWindow {
    M30,
    H1,
    H2,
    H6,
    H12,
    H24,
    H48,
}

impl TimeWindow {
    pub const ALL: [TimeWindow; 7] = [
        TimeWindow::M30,
        TimeWindow::H1,
        TimeWindow::H2,
        TimeWindow::H6,
        TimeWindow::H12,
        TimeWindow::H24,
        TimeWindow::H48,
    ];

    pub fn value(self) -> &'static str {
        match self {
            TimeWindow::M30 => "30m",
            TimeWindow::H1 => "1h",
            TimeWindow::H2 => "2h",
            TimeWindow::H6 => "6h",
            TimeWindow::H12 => "12h",
            TimeWindow::H24 => "24h",
            TimeWindow::H48 => "48h",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TimeWindow::M30 => "30min",
            other => other.value(),
        }
    }

    pub fn from_value(s: &str) -> TimeWindow {
        TimeWindow::ALL
            .into_iter()
            .find(|w| w.value() == s)
            .unwrap_or(TimeWindow::H1)
    }

    fn millis(self) -> f64 {
        let minutes = match self {
            TimeWindow::M30 => 30.0,
            TimeWindow::H1 => 60.0,
            TimeWindow::H2 => 120.0,
            TimeWindow::H6 => 360.0,
            TimeWindow::H12 => 720.0,
            TimeWindow::H24 => 1440.0,
            TimeWindow::H48 => 2880.0,
        };
        minutes * 60_000.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshInterval {
    Realtime,
    M1,
    M5,
    M10,
    M20,
    M30,
}

impl RefreshInterval {
    pub const ALL: [RefreshInterval; 6] = [
        RefreshInterval::Realtime,
        RefreshInterval::M1,
        RefreshInterval::M5,
        RefreshInterval::M10,
        RefreshInterval::M20,
        RefreshInterval::M30,
    ];

    pub fn value(self) -> &'static str {
        match self {
            RefreshInterval::Realtime => "realtime",
            RefreshInterval::M1 => "1m",
            RefreshInterval::M5 => "5m",
            RefreshInterval::M10 => "10m",
            RefreshInterval::M20 => "20m",
            RefreshInterval::M30 => "30m",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RefreshInterval::Realtime => "Tempo real",
            RefreshInterval::M1 => "1min",
            RefreshInterval::M5 => "5min",
            RefreshInterval::M10 => "10min",
            RefreshInterval::M20 => "20min",
            RefreshInterval::M30 => "30min",
        }
    }

    pub fn from_value(s: &str) -> RefreshInterval {
        RefreshInterval::ALL
            .into_iter()
            .find(|r| r.value() == s)
            .unwrap_or(RefreshInterval::Realtime)
    }

    /// Total seconds between refreshes, or `None` for realtime.
    fn secs(self) -> Option<u32> {
        match self {
            RefreshInterval::Realtime => None,
            RefreshInterval::M1 => Some(60),
            RefreshInterval::M5 => Some(300),
            RefreshInterval::M10 => Some(600),
            RefreshInterval::M20 => Some(1200),
            RefreshInterval::M30 => Some(1800),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Stream,
    Paginated,
}

// --- State ---

#[derive(Clone, Copy)]
pub struct LogsState {
    pub logs: RwSignal<Vec<LogEntry>>,
    pub containers: RwSignal<Vec<ContainerInfo>>,
    pub container_id: RwSignal<Option<String>>,
    pub search: RwSignal<String>,
    pub key_filters: RwSignal<HashMap<String, String>>,
    pub paused: RwSignal<bool>,
    pub time_window: RwSignal<TimeWindow>,
    pub refresh_interval: RwSignal<RefreshInterval>,
    pub countdown: RwSignal<Option<u32>>,
    pub view_mode: RwSignal<ViewMode>,
    pub page: RwSignal<usize>,

    pub filtered: Memo<Vec<LogEntry>>,
    pub key_values: Memo<Vec<(String, Vec<String>)>>,
    pub total_pages: Memo<usize>,
    pub clamped_page: Memo<usize>,
    pub paginated: Memo<Vec<LogEntry>>,
}

impl LogsState {
    pub fn new() -> LogsState {
        let logs = RwSignal::new(Vec::<LogEntry>::new());
        let containers = RwSignal::new(Vec::<ContainerInfo>::new());
        let container_id = RwSignal::new(None::<String>);
        let search = RwSignal::new(String::new());
        let key_filters = RwSignal::new(HashMap::<String, String>::new());
        let paused = RwSignal::new(false);
        let time_window = RwSignal::new(TimeWindow::H1);
        let refresh_interval = RwSignal::new(RefreshInterval::Realtime);
        let countdown = RwSignal::new(None::<u32>);
        let view_mode = RwSignal::new(ViewMode::Stream);
        let page = RwSignal::new(1usize);

        let filtered = Memo::new(move |_| {
            let cid = container_id.get();
            let search = search.get().to_lowercase();
            let kf = key_filters.get();
            logs.get()
                .into_iter()
                .filter(|l| {
                    if let Some(ref id) = cid {
                        if &l.container_id != id {
                            return false;
                        }
                    }
                    if !search.is_empty() && !l.raw.to_lowercase().contains(&search) {
                        return false;
                    }
                    if !kf.is_empty() {
                        if !l.is_json {
                            return false;
                        }
                        for (k, v) in &kf {
                            let actual = l.data.get(k).map(json_to_string).unwrap_or_default();
                            if &actual != v {
                                return false;
                            }
                        }
                    }
                    true
                })
                .collect::<Vec<_>>()
        });

        let key_values = Memo::new(move |_| {
            let cid = container_id.get();
            let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for l in logs.get().iter() {
                if let Some(ref id) = cid {
                    if &l.container_id != id {
                        continue;
                    }
                }
                if !l.is_json {
                    continue;
                }
                if let Some(obj) = l.data.as_object() {
                    for (k, v) in obj {
                        if k == "msg" || k == "ts" {
                            continue;
                        }
                        map.entry(k.clone()).or_default().insert(json_to_string(v));
                    }
                }
            }
            map.into_iter()
                .map(|(k, set)| (k, set.into_iter().collect::<Vec<_>>()))
                .collect::<Vec<_>>()
        });

        let total_pages =
            Memo::new(move |_| filtered.get().len().div_ceil(PAGE_SIZE).max(1));
        let clamped_page = Memo::new(move |_| page.get().min(total_pages.get()));
        let paginated = Memo::new(move |_| {
            let start = (clamped_page.get().saturating_sub(1)) * PAGE_SIZE;
            filtered
                .get()
                .into_iter()
                .skip(start)
                .take(PAGE_SIZE)
                .collect::<Vec<_>>()
        });

        let state = LogsState {
            logs,
            containers,
            container_id,
            search,
            key_filters,
            paused,
            time_window,
            refresh_interval,
            countdown,
            view_mode,
            page,
            filtered,
            key_values,
            total_pages,
            clamped_page,
            paginated,
        };

        state.setup_historical_fetch();
        state.setup_refresh_timer();
        state
    }

    /// Re-fetch the historical window on mount and whenever it changes.
    fn setup_historical_fetch(&self) {
        let logs = self.logs;
        let time_window = self.time_window;
        Effect::new(move |_| {
            let since = iso_since(time_window.get().millis());
            spawn_local(async move {
                if let Ok(data) = api::fetch_logs_since(&since, MAX_LOGS).await {
                    logs.set(data);
                }
            });
        });
    }

    /// Drive the countdown + periodic refetch when a refresh interval is set.
    fn setup_refresh_timer(&self) {
        let logs = self.logs;
        let time_window = self.time_window;
        let refresh_interval = self.refresh_interval;
        let countdown = self.countdown;
        let handle: StoredValue<Option<IntervalHandle>> = StoredValue::new(None);

        Effect::new(move |_| {
            // Clear any previous timer.
            handle.update_value(|h| {
                if let Some(h) = h.take() {
                    h.clear();
                }
            });

            match refresh_interval.get().secs() {
                None => countdown.set(None),
                Some(total) => {
                    countdown.set(Some(total));
                    let new_handle = set_interval_with_handle(
                        move || {
                            let c = countdown.get_untracked().unwrap_or(total);
                            if c <= 1 {
                                let since = iso_since(time_window.get_untracked().millis());
                                spawn_local(async move {
                                    if let Ok(d) = api::fetch_logs_since(&since, MAX_LOGS).await {
                                        logs.set(d);
                                    }
                                });
                                countdown.set(Some(total));
                            } else {
                                countdown.set(Some(c - 1));
                            }
                        },
                        Duration::from_secs(1),
                    )
                    .ok();
                    handle.set_value(new_handle);
                }
            }
        });
    }

    /// Apply an incoming WebSocket message to the state.
    pub fn handle_message(&self, msg: WsMessage) {
        match msg {
            WsMessage::Containers { containers } => self.containers.set(containers),
            // Keys are derived from the loaded logs (see note above), so the
            // server's keys_update is acknowledged but not stored.
            WsMessage::KeysUpdate { .. } => {}
            WsMessage::Log(entry) => {
                if self.paused.get_untracked() {
                    return;
                }
                if self.refresh_interval.get_untracked() != RefreshInterval::Realtime {
                    return;
                }
                self.logs.update(|v| {
                    v.insert(0, entry);
                    if v.len() > MAX_LOGS {
                        v.truncate(MAX_LOGS);
                    }
                });
            }
        }
    }

    // --- Setters (reset pagination on filter changes, like the TS hook) ---

    pub fn set_container_id(&self, id: Option<String>) {
        self.container_id.set(id);
        self.page.set(1);
    }

    pub fn set_search(&self, search: String) {
        self.search.set(search);
        self.page.set(1);
    }

    pub fn set_key_filter(&self, key: String, value: String) {
        self.key_filters.update(|m| {
            if value.is_empty() {
                m.remove(&key);
            } else {
                m.insert(key, value);
            }
        });
        self.page.set(1);
    }

    pub fn clear_logs(&self) {
        self.logs.set(Vec::new());
    }

    pub fn toggle_paused(&self) {
        self.paused.update(|p| *p = !*p);
    }

    pub fn next_page(&self) {
        let total = self.total_pages.get_untracked();
        self.page.update(|p| *p = (*p + 1).min(total));
    }

    pub fn prev_page(&self) {
        self.page.update(|p| *p = p.saturating_sub(1).max(1));
    }

    pub fn go_to_page(&self, p: usize) {
        self.page.set(p.max(1));
    }
}

fn json_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// ISO-8601 timestamp for `now - window_ms`, computed via the JS `Date` API.
fn iso_since(window_ms: f64) -> String {
    let now = js_sys::Date::now();
    let date = js_sys::Date::new(&JsValue::from_f64(now - window_ms));
    date.to_iso_string().as_string().unwrap_or_default()
}
