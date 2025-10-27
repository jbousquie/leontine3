//! Main entry point for the Leontine application.
use leptos::prelude::*;

mod components;
mod context;

use components::file_area::LeontineFileArea;
use components::header::LeontineHeader;
use components::settings::LeontineSettings;
use components::transcription_area::LeontineTranscriptionArea;

/// The main application component.
#[component]
fn App() -> impl IntoView {
    view! {
        <main id="app">
            <LeontineHeader />
            <LeontineSettings />
            <LeontineFileArea />
            <LeontineTranscriptionArea />
        </main>
    }
}

/// The entry point of the application.
fn main() {
    mount_to_body(|| view! { <App /> });
}
