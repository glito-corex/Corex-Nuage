# Corex Nuage

Corex Nuage is a lightweight desktop application built with Rust and Tauri 2. It provides access to the Corex Nuage image generation experience hosted on Perchance through a standalone desktop window.

## Technologies

- Rust
- Tauri 2
- WebView2
- JavaScript

## Features

- Dedicated desktop application.
- Loads the Corex Nuage platform from Perchance.
- Lightweight executable and installer.
- Single-instance application support.
- Automatic removal of selected Perchance interface elements.
- External links open in the default browser.
- F5 and Ctrl+R support for reloading the application.
- Resizable window.
- Custom application icon.

## Window Configuration

- Default width: 1000 pixels.
- Default height: 700 pixels.
- Minimum width: 700 pixels.
- Minimum height: 550 pixels.

## Project Structure

```text
Corex-nuage/
├── dist/
│   └── index.html
├── ressources/
│   ├── disabled
│   └── nuage.ico
├── src-tauri/
│   ├── src/
│   │   └── main.rs
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── package.json
├── package-lock.json
└── README.md
```

## Installation

Download the latest Windows installer from the GitHub Releases section.

Run the installer and follow the installation instructions.

## Development

Requirements:

- Rust
- Cargo
- Node.js
- npm
- Microsoft Edge WebView2 Runtime
- Tauri Windows development prerequisites

Install dependencies:

```bash
npm install
```

Run in development mode:

```bash
npm run dev
```

Build the application:

```bash
npm run build
```

The Windows installer will be generated in:

```text
src-tauri/target/release/bundle/nsis/
```

## License

MIT License
