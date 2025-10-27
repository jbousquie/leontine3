//! The header component of the application.

use leptos::prelude::*;
#[component]
pub fn LeontineHeader() -> impl IntoView {
    view! {
        <header>
            <div class="logo-container">
                <img src="/icons/icon-1024.png" alt="Leontine Logo" class="logo" />
                <h1>Leontine</h1>
                <p>Audio Transcription Client</p>
            </div>
        </header>
    }
}
