use leptos::prelude::*;

use crate::logs::LogsState;

#[component]
pub fn Sidebar(state: LogsState) -> impl IntoView {
    view! {
        <aside class="flex w-64 shrink-0 flex-col gap-4 overflow-y-auto border-r border-gray-800 p-3">
            // Container selector
            <section>
                <h3 class="mb-1.5 text-xs font-semibold uppercase tracking-wider text-gray-500">
                    "Container"
                </h3>
                <select
                    prop:value=move || state.container_id.get().unwrap_or_default()
                    on:change:target=move |ev| {
                        let v = ev.target().value();
                        state.set_container_id(if v.is_empty() { None } else { Some(v) });
                    }
                    class="w-full rounded border border-gray-700 bg-gray-800 px-2 py-1.5 text-sm text-white outline-none focus:ring-1 focus:ring-gray-600"
                >
                    <option value="">"Todos"</option>
                    <For
                        each=move || state.containers.get()
                        key=|c| c.id.clone()
                        children=move |c| {
                            view! { <option value=c.id.clone()>{c.name.clone()}</option> }
                        }
                    />
                </select>
            </section>

            // JSON key filters
            <Show when=move || !state.key_values.get().is_empty()>
                <section>
                    <h3 class="mb-1.5 text-xs font-semibold uppercase tracking-wider text-gray-500">
                        "Filtros JSON"
                    </h3>
                    <div class="flex flex-col gap-2">
                        <For
                            each=move || state.key_values.get()
                            key=|(k, _)| k.clone()
                            children=move |(key, values)| {
                                let key_label = key.clone();
                                let key_value = key.clone();
                                let key_change = key.clone();
                                view! {
                                    <div>
                                        <label class="mb-0.5 block text-xs text-gray-400">
                                            {key_label}
                                        </label>
                                        <select
                                            prop:value=move || {
                                                state
                                                    .key_filters
                                                    .with(|m| m.get(&key_value).cloned().unwrap_or_default())
                                            }
                                            on:change:target=move |ev| {
                                                state.set_key_filter(key_change.clone(), ev.target().value())
                                            }
                                            class="w-full rounded border border-gray-700 bg-gray-800 px-2 py-1.5 text-sm text-white outline-none focus:ring-1 focus:ring-gray-600"
                                        >
                                            <option value="">"Todos"</option>
                                            {values
                                                .into_iter()
                                                .map(|v| view! { <option value=v.clone()>{v.clone()}</option> })
                                                .collect_view()}
                                        </select>
                                    </div>
                                }
                            }
                        />
                    </div>
                </section>
            </Show>
        </aside>
    }
}
