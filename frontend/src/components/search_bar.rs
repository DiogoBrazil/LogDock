use leptos::prelude::*;

use crate::icons::IconSearch;
use crate::logs::LogsState;

#[component]
pub fn SearchBar(state: LogsState) -> impl IntoView {
    view! {
        <div class="relative max-w-md flex-1">
            <span class="pointer-events-none absolute left-2 top-1/2 -translate-y-1/2 text-gray-500">
                <IconSearch class="h-4 w-4" />
            </span>
            <input
                type="text"
                placeholder="Buscar nos logs..."
                prop:value=move || state.search.get()
                on:input:target=move |ev| state.set_search(ev.target().value())
                class="w-full rounded bg-gray-800 py-1 pl-8 pr-2 text-xs text-gray-200 outline-none focus:ring-1 focus:ring-gray-600"
            />
        </div>
    }
}
