# Config Master CLI

A lightweight Rust command-line tool for reading and updating JSON configuration.

## Download

Download `config-master-cli-v0.1.0-windows-x86_64.zip` from the GitHub Releases page. Extract it and keep the `config` folder beside `rust-cli.exe`.

## Usage

```powershell
rust-cli.exe get
rust-cli.exe get theme
rust-cli.exe set theme dark
rust-cli.exe set max_items 25
rust-cli.exe set tags "demo,terminal,rust"
```

Run `rust-cli.exe` without arguments for interactive mode.

## Build

```powershell
cargo build --release
```
