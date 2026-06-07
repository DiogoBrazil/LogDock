use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::auth::use_auth;

#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = use_auth();
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let loading = RwSignal::new(false);

    // Already logged in? Go straight to the dashboard.
    let nav_redirect = use_navigate();
    Effect::new(move |_| {
        if auth.is_authenticated() {
            nav_redirect("/", Default::default());
        }
    });

    let navigate = use_navigate();
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(String::new());
        loading.set(true);
        let navigate = navigate.clone();
        let user = username.get();
        let pass = password.get();
        spawn_local(async move {
            match auth.login(user, pass).await {
                Ok(()) => navigate("/", Default::default()),
                Err(_) => error.set("Utilizador ou senha inválidos".to_string()),
            }
            loading.set(false);
        });
    };

    view! {
        <div class="flex min-h-screen items-center justify-center bg-gray-900 p-4">
            <div class="w-full max-w-md">
                <h1 class="mb-8 text-center text-4xl font-bold text-white">"LogDock"</h1>
                <div class="rounded-lg bg-gray-800 p-8 shadow-xl">
                    <form on:submit=on_submit class="space-y-6">
                        <Show when=move || !error.get().is_empty()>
                            <div class="rounded bg-red-900/50 px-4 py-3 text-sm text-red-200">
                                {move || error.get()}
                            </div>
                        </Show>
                        <div>
                            <label class="mb-2 block text-sm font-medium text-gray-300">
                                "Utilizador"
                            </label>
                            <input
                                type="text"
                                prop:value=move || username.get()
                                on:input:target=move |ev| username.set(ev.target().value())
                                class="w-full rounded border border-gray-600 bg-gray-700 px-4 py-2 text-white outline-none focus:border-blue-500"
                                required
                                autofocus
                            />
                        </div>
                        <div>
                            <label class="mb-2 block text-sm font-medium text-gray-300">
                                "Senha"
                            </label>
                            <input
                                type="password"
                                prop:value=move || password.get()
                                on:input:target=move |ev| password.set(ev.target().value())
                                class="w-full rounded border border-gray-600 bg-gray-700 px-4 py-2 text-white outline-none focus:border-blue-500"
                                required
                            />
                        </div>
                        <button
                            type="submit"
                            disabled=move || loading.get()
                            class="w-full rounded bg-blue-600 px-4 py-2 font-medium text-white transition-colors hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
                        >
                            {move || if loading.get() { "Entrando..." } else { "Entrar" }}
                        </button>
                    </form>
                </div>
            </div>
        </div>
    }
}
