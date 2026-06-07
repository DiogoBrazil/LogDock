//! Authentication state, ported from `AuthProvider`/`useAuth`. The JWT and user
//! info live in localStorage; a reactive signal mirrors them for the UI.

use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;

use crate::api;

#[derive(Clone)]
pub struct User {
    pub username: String,
}

#[derive(Clone, Copy)]
pub struct AuthState {
    pub user: RwSignal<Option<User>>,
}

impl AuthState {
    pub fn is_authenticated(&self) -> bool {
        self.user.with(|u| u.is_some())
    }

    pub fn username(&self) -> Option<String> {
        self.user.with(|u| u.as_ref().map(|u| u.username.clone()))
    }

    /// Perform login: call the API, persist the session, update the signal.
    pub async fn login(&self, username: String, password: String) -> Result<(), String> {
        let resp = api::login(&username, &password).await?;

        LocalStorage::set("token", &resp.token).ok();
        LocalStorage::set("username", &resp.username).ok();
        LocalStorage::set("role", resp.role.to_string()).ok();

        self.user.set(Some(User {
            username: resp.username,
        }));
        Ok(())
    }

    /// Clear the session.
    pub fn logout(&self) {
        LocalStorage::delete("token");
        LocalStorage::delete("username");
        LocalStorage::delete("role");
        self.user.set(None);
    }
}

fn load_stored_user() -> Option<User> {
    let _token: String = LocalStorage::get("token").ok()?;
    let username: String = LocalStorage::get("username").ok()?;
    Some(User { username })
}

/// Create the auth context and provide it to the app.
pub fn provide_auth() {
    let user = RwSignal::new(load_stored_user());
    provide_context(AuthState { user });
}

/// Read the auth context.
pub fn use_auth() -> AuthState {
    use_context::<AuthState>().expect("AuthState was provided at the app root")
}
