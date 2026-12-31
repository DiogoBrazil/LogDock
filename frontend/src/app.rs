use leptos::prelude::*;
use leptos_router::components::{Redirect, Route, Router, Routes};
use leptos_router::hooks::use_navigate;
use leptos_router::path;

use crate::auth::{provide_auth, use_auth};
use crate::components::dashboard::Dashboard;
use crate::components::login::LoginPage;
use crate::util::BASE;

#[component]
pub fn App() -> impl IntoView {
    provide_auth();

    view! {
        <Router base=BASE>
            <Routes fallback=|| view! { <Redirect path="/" /> }>
                <Route path=path!("/login") view=LoginPage />
                <Route path=path!("/") view=ProtectedDashboard />
            </Routes>
        </Router>
    }
}

/// Renders the dashboard only when authenticated; otherwise redirects to login.
#[component]
fn ProtectedDashboard() -> impl IntoView {
    let auth = use_auth();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if !auth.is_authenticated() {
            navigate("/login", Default::default());
        }
    });

    view! {
        <Show when=move || auth.is_authenticated() fallback=|| ()>
            <Dashboard />
        </Show>
    }
}
