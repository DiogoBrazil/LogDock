use std::time::Duration;

use leptos::prelude::*;
use logdock_shared::LogEntry;

use crate::icons::{IconCheck, IconCopy};
use crate::util::{container_color, copy_to_clipboard, level_badge_color};

#[component]
pub fn LogRow(entry: LogEntry) -> impl IntoView {
    let expanded = RwSignal::new(false);
    let copied = RwSignal::new(false);

    let is_stderr = entry.stream == "stderr";
    let ts = format_ts(&entry);
    let container_name = entry.container_name.clone();
    let stream = entry.stream.clone();
    let color = container_color(&entry.container_id);
    let summary = make_summary(&entry);
    let pretty = make_pretty(&entry);
    let level = entry
        .data
        .get("level")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let pretty_for_copy = pretty.clone();
    let on_copy = move |ev: leptos::ev::MouseEvent| {
        ev.stop_propagation();
        copy_to_clipboard(&pretty_for_copy);
        copied.set(true);
        set_timeout(move || copied.set(false), Duration::from_secs(2));
    };

    let row_class = move || {
        let state = if expanded.get() {
            "bg-gray-800/70"
        } else if is_stderr {
            "bg-red-950/20 hover:bg-red-950/30"
        } else {
            "hover:bg-gray-800/50"
        };
        format!("border-b border-gray-800/30 transition-colors duration-150 {state}")
    };

    let stream_class = if is_stderr {
        "shrink-0 text-red-400"
    } else {
        "shrink-0 text-green-400"
    };

    view! {
        <div class=row_class style=format!("border-left: 3px solid {color}")>
            <div
                class="flex cursor-pointer items-center gap-2 px-4 py-2 font-mono text-xs"
                on:click=move |_| expanded.update(|e| *e = !*e)
            >
                <span class="shrink-0 text-gray-500">{ts}</span>
                <span class="shrink-0 text-blue-400">{container_name}</span>
                <span class=stream_class>{stream}</span>
                {level
                    .map(|lvl| {
                        let cls = level_badge_color(&lvl);
                        view! {
                            <span class=format!(
                                "shrink-0 rounded px-1.5 py-0.5 text-xs font-semibold text-white {cls}",
                            )>{lvl.to_uppercase()}</span>
                        }
                    })}
                <span class="min-w-0 flex-1 truncate text-gray-300">{summary}</span>
                <button
                    on:click=on_copy
                    class="shrink-0 rounded p-1 text-gray-500 hover:bg-gray-700 hover:text-gray-300"
                    title="Copiar log"
                >
                    {move || {
                        if copied.get() {
                            view! { <IconCheck class="h-3.5 w-3.5 text-green-400" /> }.into_any()
                        } else {
                            view! { <IconCopy class="h-3.5 w-3.5" /> }.into_any()
                        }
                    }}
                </button>
            </div>
            <Show when=move || expanded.get()>
                <pre class="whitespace-pre-wrap break-all bg-gray-900/80 px-4 py-2 text-xs text-gray-300">
                    {pretty.clone()}
                </pre>
            </Show>
        </div>
    }
}

fn format_ts(entry: &LogEntry) -> String {
    entry
        .timestamp
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string()
}

fn make_summary(entry: &LogEntry) -> String {
    if entry.is_json && !entry.data.is_null() {
        truncate(&entry.data.to_string(), 120)
    } else {
        entry.raw.clone()
    }
}

fn make_pretty(entry: &LogEntry) -> String {
    if entry.is_json && !entry.data.is_null() {
        serde_json::to_string_pretty(&entry.data).unwrap_or_else(|_| entry.raw.clone())
    } else {
        entry.raw.clone()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        let truncated: String = s.chars().take(max).collect();
        format!("{truncated}…")
    } else {
        s.to_string()
    }
}
