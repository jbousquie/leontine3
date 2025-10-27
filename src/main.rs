use leptos::prelude::*;

mod components;
mod context;

use components::header::LeontineHeader;

/// The main application component.
#[component]
fn App() -> impl IntoView {
    view! {
        <main id="app">
            <LeontineHeader />
        </main>
    }
}

/// The entry point of the application.
fn main() {
    // Mount the application to the document body.
    mount_to_body(|| view! { <App /> });
}
