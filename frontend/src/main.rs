mod api;
mod app;
mod auth;
mod components;
mod icons;
mod logs;
mod util;
mod ws;

use app::App;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
