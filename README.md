# Leontine3

A modern, responsive client application for audio transcription using the WhisperX API.
Coded with Rust and [Leptos](https://leptos.dev).

## Project Goals

- Create a user-friendly interface for audio transcription services
- Implement a responsive design that works well on both desktop and mobile devices
- Support Progressive Web App (PWA) capabilities for installation on various devices
- Provide a clean, intuitive UI for uploading audio files and managing transcription settings
- Display real-time transcription status with queue position and visual progress indicators
- Enable easy access to transcription results with downloading options
- Store user preferences for seamless experience across sessions
- Persist transcription jobs across browser sessions

## Features

- **Authentication Management**: Store and manage API credentials securely.
- **File Upload**: Simple file selection interface for audio files.
- **Status Tracking**: Real-time updates on transcription progress and queue position.
- **Result Management**: Download transcription results as text files.
- **Responsive Design**: Works on desktop, tablet, and mobile devices.
- **Offline Capabilities**: PWA support for installation and basic offline functionality.
- **Job Persistence**: Resume transcription jobs after browser restart or page reload.
- **Enhanced Visual Indicators**: Animated hourglass and status messages to clearly show when a job is processing.

### File structure

The project is organized into the following directories and files:

-   **`src/`**: Contains the Rust source code for the application.
    -   **`main.rs`**: The main entry point for the Leptos application.
    -   **`components/`**: Holds the UI components.
        -   `header.rs`: The application header.
        -   `settings.rs`: The settings view.
        -   `file_area.rs`: The file upload area.
        -   `transcription_area.rs`: The transcription display area.
    -   **`context/`**: Manages the global application state.
        -   `leontine.rs`: Defines the `Leontine` global context.
-   **`index.html`**: The main HTML file, which serves as the entry point for the web application.
-   **`style.css`**: The main stylesheet for the application.
-   **`reactive.css`**: A stylesheet for reactive components.
-   **`manifest.json`**: The PWA manifest file.
-   **`sw.js`**: The service worker for the PWA.
-   **`icons/`**: Contains the application icons.


## WhisperX API

Leontine is designed to work with the WhisperX API, which provides powerful audio transcription services. For more information about the API, see the [WhisperX API repository](https://github.com/jbousquie/whisper_api).

## License

[MIT License](LICENSE)
