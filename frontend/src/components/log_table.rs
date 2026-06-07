use leptos::html;
use leptos::prelude::*;

use crate::components::log_row::LogRow;
use crate::logs::{LogsState, ViewMode};

const ROW_HEIGHT: f64 = 36.0;
const OVERSCAN: usize = 20;

#[component]
pub fn LogTable(state: LogsState) -> impl IntoView {
    view! {
        {move || match state.view_mode.get() {
            ViewMode::Paginated => view! { <PaginatedView state=state /> }.into_any(),
            ViewMode::Stream => view! { <StreamView state=state /> }.into_any(),
        }}
    }
}

/// Virtualized stream view: renders only the visible window of rows, computed
/// from scroll position, with a full-height spacer to keep the scrollbar right.
#[component]
fn StreamView(state: LogsState) -> impl IntoView {
    let scroll_top = RwSignal::new(0.0_f64);
    let viewport = RwSignal::new(600.0_f64);
    let container_ref = NodeRef::<html::Div>::new();

    // Measure the viewport height once the element is mounted.
    Effect::new(move |_| {
        if let Some(el) = container_ref.get() {
            viewport.set(el.client_height() as f64);
        }
    });

    let on_scroll = move |_| {
        if let Some(el) = container_ref.get_untracked() {
            scroll_top.set(el.scroll_top() as f64);
            viewport.set(el.client_height() as f64);
        }
    };

    // (start, end) indices of the visible window.
    let range = move || {
        let n = state.filtered.with(Vec::len);
        let start = ((scroll_top.get() / ROW_HEIGHT).floor() as usize)
            .saturating_sub(OVERSCAN)
            .min(n);
        let visible = ((viewport.get() / ROW_HEIGHT).ceil() as usize) + OVERSCAN * 2;
        let end = (start + visible).min(n);
        (start, end)
    };

    let total_height = move || state.filtered.with(Vec::len) as f64 * ROW_HEIGHT;

    view! {
        <div class="relative flex-1">
            <div node_ref=container_ref on:scroll=on_scroll class="h-full overflow-auto">
                <div style=move || {
                    format!("position: relative; height: {}px;", total_height())
                }>
                    <div style=move || {
                        format!("position: absolute; left: 0; right: 0; top: {}px;", range().0 as f64 * ROW_HEIGHT)
                    }>
                        <For
                            each=move || {
                                let (start, end) = range();
                                state.filtered.get()[start..end].to_vec()
                            }
                            key=|l| l.id.clone()
                            children=move |entry| view! { <LogRow entry=entry /> }
                        />
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn PaginatedView(state: LogsState) -> impl IntoView {
    let at_first = move || state.clamped_page.get() <= 1;
    let at_last = move || state.clamped_page.get() >= state.total_pages.get();

    view! {
        <div class="flex flex-1 flex-col">
            <div class="flex-1 overflow-auto">
                <For
                    each=move || state.paginated.get()
                    key=|l| l.id.clone()
                    children=move |entry| view! { <LogRow entry=entry /> }
                />
            </div>
            <div class="flex shrink-0 items-center justify-center gap-2 border-t border-gray-800 px-3 py-2">
                <button
                    on:click=move |_| state.go_to_page(1)
                    disabled=at_first
                    class="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
                >
                    "«"
                </button>
                <button
                    on:click=move |_| state.prev_page()
                    disabled=at_first
                    class="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
                >
                    "‹"
                </button>
                <span class="text-xs text-gray-400">
                    "Página " {move || state.clamped_page.get()} " de "
                    {move || state.total_pages.get()}
                </span>
                <button
                    on:click=move |_| state.next_page()
                    disabled=at_last
                    class="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
                >
                    "›"
                </button>
                <button
                    on:click=move |_| state.go_to_page(state.total_pages.get_untracked())
                    disabled=at_last
                    class="rounded bg-gray-800 px-2 py-1 text-sm text-gray-300 disabled:opacity-40"
                >
                    "»"
                </button>
            </div>
        </div>
    }
}
