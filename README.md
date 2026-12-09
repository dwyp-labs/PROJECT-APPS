# Pocket Ledger

A responsive finance dashboard built with Rust and Dioxus. It starts with an empty ledger and supports adding, editing, and deleting transactions; searching, filtering, and sorting; setting a monthly budget; viewing spending insights; and switching themes.

## Run on the web

Install Rust and the Dioxus CLI, then add the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
dx serve
```

## Run as a desktop app

```sh
cargo run --no-default-features --features desktop
```

## Build for mobile

The app's UI is shared across Dioxus platforms. Select the `mobile` Cargo feature when building for Android or iOS with the Dioxus CLI; platform SDK requirements are documented in the [Dioxus getting started guide](https://dioxuslabs.com/learn/0.7/getting_started/).

Transactions and settings are held in app memory for the current session and reset when the app reloads; persistent storage is not configured yet.
