# Pocket Ledger

A responsive finance dashboard built with Rust and Dioxus. It includes a cash-flow view, spending categories, monthly budget progress, searchable transactions, and an in-memory add-transaction form.

## Run on the web

Install Rust and the Dioxus CLI, then add the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli
dx serve --platform web
```

## Run as a desktop app

```sh
cargo run --no-default-features --features desktop
```

## Build for mobile

The app's UI is shared across Dioxus platforms. Select the `mobile` Cargo feature when building for Android or iOS with the Dioxus CLI; platform SDK requirements are documented in the [Dioxus getting started guide](https://dioxuslabs.com/learn/0.6/getting_started/).

The dashboard currently uses sample data held in app state; it does not persist transactions between launches.
