# Spoon

Spoon is a package manager for Windows and a Rust reimplementation of [Scoop](https://scoop.sh).

## Why

Scoop is a great package manager, but it being written in PowerShell makes it quite slow to install, update and manage app installs. This project aims to improve on that.

## Build

### Requirements

- [Rust toolchain](https://rustup.rs)

### Build the app

```sh
cargo build --release
```

### Run the app

```sh
cargo run --release -- --help
```

### Install

```sh
cargo install --path .
```
