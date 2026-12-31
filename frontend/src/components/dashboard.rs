use leptos::prelude::*;

use crate::auth::use_auth;
use crate::components::log_table::LogTable;
use crate::components::search_bar::SearchBar;
use crate::components::sidebar::Sidebar;
use crate::icons::{
    IconDownload, IconLayoutList, IconLogOut, IconPause, IconPlay, IconTableProperties, IconTrash,
    IconWifi, IconWifiOff,
};
use crate::logs::{LogsState, RefreshInterval, TimeWindow, ViewMode};
use crate::util::{download_file, export_logs};
use crate::ws::use_websocket;

#[component]
pub fn Dashboard() -> impl IntoView {
    let state = LogsState::new();
    let connected = use_websocket(state);
    let auth = use_auth();
    let export_open = RwSignal::new(false);

    let do_export = move |format: &'static str| {
        let logs = state.filtered.get_untracked();
        let content = export_logs(&logs, format);
        let (mime, ext) = if format == "json" {
            ("application/json", "json")
        } else {
            ("text/plain", "txt")
        };
        download_file(&content, &format!("logs-{}.{ext}", file_timestamp()), mime);
        export_open.set(false);
    };

    view! {
        <div class="flex h-screen flex-col bg-gray-950 text-gray-100">
            // Toolbar
            <header class="flex shrink-0 items-center gap-3 border-b border-gray-800 px-3 py-2">
                <h1 class="text-sm font-bold tracking-wide text-gray-300">"LogDock"</h1>

                <SearchBar state=state />

                <select
                    prop:value=move || state.time_window.get().value()
                    on:change:target=move |ev| {
                        state.time_window.set(TimeWindow::from_value(&ev.target().value()))
                    }
                    class="rounded bg-gray-800 px-2 py-1 text-xs text-gray-300 outline-none focus:ring-1 focus:ring-gray-600"
                    title="Janela de tempo"
                >
                    {TimeWindow::ALL
                        .into_iter()
                        .map(|w| view! { <option value=w.value()>{w.label()}</option> })
                        .collect_view()}
                </select>

                <select
                    prop:value=move || state.refresh_interval.get().value()
                    on:change:target=move |ev| {
                        state.refresh_interval.set(RefreshInterval::from_value(&ev.target().value()))
                    }
                    class="rounded bg-gray-800 px-2 py-1 text-xs text-gray-300 outline-none focus:ring-1 focus:ring-gray-600"
                    title="Intervalo de atualização"
                >
                    {RefreshInterval::ALL
                        .into_iter()
                        .map(|r| view! { <option value=r.value()>{r.label()}</option> })
                        .collect_view()}
                </select>

                <Show when=move || state.countdown.get().is_some()>
                    <span class="text-xs text-yellow-400" title="Próxima atualização">
                        {move || format_countdown(state.countdown.get().unwrap_or(0))}
                    </span>
                </Show>

                <span class="text-xs text-gray-500">
                    {move || state.filtered.get().len()} " logs"
                </span>

                // View mode toggle
                <div class="flex items-center rounded bg-gray-800">
                    <button
                        on:click=move |_| state.view_mode.set(ViewMode::Stream)
                        class=move || {
                            let active = state.view_mode.get() == ViewMode::Stream;
                            format!(
                                "rounded-l p-1.5 {}",
                                if active { "bg-gray-600 text-white" } else { "text-gray-400 hover:text-gray-200" },
                            )
                        }
                        title="Stream"
                    >
                        <IconLayoutList class="h-4 w-4" />
                    </button>
                    <button
                        on:click=move |_| state.view_mode.set(ViewMode::Paginated)
                        class=move || {
                            let active = state.view_mode.get() == ViewMode::Paginated;
                            format!(
                                "rounded-r p-1.5 {}",
                                if active { "bg-gray-600 text-white" } else { "text-gray-400 hover:text-gray-200" },
                            )
                        }
                        title="Paginado"
                    >
                        <IconTableProperties class="h-4 w-4" />
                    </button>
                </div>

                <button
                    on:click=move |_| state.toggle_paused()
                    class="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
                    title=move || if state.paused.get() { "Retomar" } else { "Pausar" }
                >
                    {move || {
                        if state.paused.get() {
                            view! { <IconPlay class="h-4 w-4" /> }.into_any()
                        } else {
                            view! { <IconPause class="h-4 w-4" /> }.into_any()
                        }
                    }}
                </button>

                <button
                    on:click=move |_| state.clear_logs()
                    class="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
                    title="Limpar logs"
                >
                    <IconTrash class="h-4 w-4" />
                </button>

                // Export dropdown
                <div class="relative">
                    <button
                        on:click=move |_| export_open.update(|o| *o = !*o)
                        class="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
                        title="Exportar logs"
                    >
                        <IconDownload class="h-4 w-4" />
                    </button>
                    <Show when=move || export_open.get()>
                        <>
                            <div
                                class="fixed inset-0 z-10"
                                on:click=move |_| export_open.set(false)
                            ></div>
                            <div class="absolute right-0 top-full z-20 mt-1 flex flex-col overflow-hidden rounded border border-gray-700 bg-gray-800 shadow-lg">
                                <button
                                    on:click=move |_| do_export("txt")
                                    class="whitespace-nowrap px-3 py-1.5 text-left text-xs text-gray-300 hover:bg-gray-700"
                                >
                                    "Exportar como TXT"
                                </button>
                                <button
                                    on:click=move |_| do_export("json")
                                    class="whitespace-nowrap px-3 py-1.5 text-left text-xs text-gray-300 hover:bg-gray-700"
                                >
                                    "Exportar como JSON"
                                </button>
                            </div>
                        </>
                    </Show>
                </div>

                <div
                    class="flex items-center gap-1"
                    title=move || if connected.get() { "Conectado" } else { "Desconectado" }
                >
                    {move || {
                        if connected.get() {
                            view! { <IconWifi class="h-4 w-4 text-green-400" /> }.into_any()
                        } else {
                            view! { <IconWifiOff class="h-4 w-4 text-red-400" /> }.into_any()
                        }
                    }}
                </div>

                <div class="ml-auto flex items-center gap-2">
                    <span class="text-xs text-gray-500">
                        {move || auth.username().unwrap_or_default()}
                    </span>
                    <button
                        on:click=move |_| auth.logout()
                        class="rounded p-1.5 text-gray-400 hover:bg-gray-800 hover:text-gray-200"
                        title="Sair"
                    >
                        <IconLogOut class="h-4 w-4" />
                    </button>
                </div>
            </header>

            // Body
            <div class="flex min-h-0 flex-1">
                <Sidebar state=state />
                <LogTable state=state />
            </div>
        </div>
    }
}

fn format_countdown(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Timestamp for export filenames: `YYYY-MM-DDTHH-MM-SS`.
fn file_timestamp() -> String {
    let iso: String = js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    iso.chars()
        .take(19)
        .map(|c| if c == ':' || c == '.' { '-' } else { c })
        .collect()
}
