//! Inline SVG icons (lucide paths) replacing the `lucide-react` dependency.
//! Each icon takes a Tailwind `class` controlling its size/color.

use leptos::prelude::*;

#[component]
fn Svg(#[prop(into)] class: String, children: Children) -> impl IntoView {
    view! {
        <svg
            class=class
            xmlns="http://www.w3.org/2000/svg"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            {children()}
        </svg>
    }
}

#[component]
pub fn IconWifi(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M12 20h.01" />
            <path d="M2 8.82a15 15 0 0 1 20 0" />
            <path d="M5 12.859a10 10 0 0 1 14 0" />
            <path d="M8.5 16.429a5 5 0 0 1 7 0" />
        </Svg>
    }
}

#[component]
pub fn IconWifiOff(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M12 20h.01" />
            <path d="M8.5 16.429a5 5 0 0 1 7 0" />
            <path d="M5 12.859a10 10 0 0 1 5.17-2.69" />
            <path d="M19 12.859a10 10 0 0 0-2.007-1.523" />
            <path d="M2 8.82a15 15 0 0 1 4.177-2.643" />
            <path d="M22 8.82a15 15 0 0 0-11.288-3.764" />
            <path d="m2 2 20 20" />
        </Svg>
    }
}

#[component]
pub fn IconPause(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <rect x="14" y="4" width="4" height="16" rx="1" />
            <rect x="6" y="4" width="4" height="16" rx="1" />
        </Svg>
    }
}

#[component]
pub fn IconPlay(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <polygon points="6 3 20 12 6 21 6 3" />
        </Svg>
    }
}

#[component]
pub fn IconTrash(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M3 6h18" />
            <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
            <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
        </Svg>
    }
}

#[component]
pub fn IconLayoutList(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <rect width="7" height="7" x="3" y="3" rx="1" />
            <rect width="7" height="7" x="3" y="14" rx="1" />
            <path d="M14 4h7" />
            <path d="M14 9h7" />
            <path d="M14 15h7" />
            <path d="M14 20h7" />
        </Svg>
    }
}

#[component]
pub fn IconTableProperties(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M15 3v18" />
            <rect width="18" height="18" x="3" y="3" rx="2" />
            <path d="M21 9H3" />
            <path d="M21 15H3" />
        </Svg>
    }
}

#[component]
pub fn IconDownload(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="7 10 12 15 17 10" />
            <line x1="12" x2="12" y1="15" y2="3" />
        </Svg>
    }
}

#[component]
pub fn IconLogOut(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
            <polyline points="16 17 21 12 16 7" />
            <line x1="21" x2="9" y1="12" y2="12" />
        </Svg>
    }
}

#[component]
pub fn IconCopy(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
            <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
        </Svg>
    }
}

#[component]
pub fn IconCheck(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <path d="M20 6 9 17l-5-5" />
        </Svg>
    }
}

#[component]
pub fn IconSearch(#[prop(into)] class: String) -> impl IntoView {
    view! {
        <Svg class>
            <circle cx="11" cy="11" r="8" />
            <path d="m21 21-4.3-4.3" />
        </Svg>
    }
}
