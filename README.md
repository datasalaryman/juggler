# Juggler

Juggler is a Rust CLI with two placeholder commands. Each prints a message and exits successfully:

- `juggler build` prints `TODO: Build the project`.
- `juggler dev` prints `TODO: Start development mode`.

## Run from source

`rust-toolchain.toml` pins Rust 1.98.1, the minimum version in `Cargo.toml`. `Cargo.next.toml` previews the same configuration with a minimum of Rust 1.99.0.

With [Rust and Cargo](https://rustup.rs/) installed, run these from the project directory:

```sh
cargo run -q             # Show available commands
cargo run -q -- build    # Placeholder for building the project
cargo run -q -- dev      # Placeholder for development mode
```

## Install and run

```sh
cargo install --path .
juggler
juggler build
juggler dev
```

Use `juggler build --help` or `juggler dev --help` to see each command's description.
