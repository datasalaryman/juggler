# Juggler

Juggler builds Solana programs and runs a JavaScript package's `build` script once all program assets are ready.

## Build a project

Install Cargo, `cargo-build-sbf`, your package manager and project dependencies first. Run from the directory containing `Cargo.toml` and `package.json`, or select the manifests explicitly:

```sh
juggler build --dry-run
juggler build
juggler build --manifest-path contracts/Cargo.toml --package-path frontend/package.json --sbf-out-dir artifacts
```

Paths are relative to the invocation directory. `--dry-run` checks prerequisites, queries `cargo metadata` and prints the plan without compiling or running package scripts.

1. Juggler requires a standalone Cargo package or workspace with at least one `cdylib` program and a nonempty `scripts.build` in the selected `package.json`.
2. It runs `cargo build-sbf --workspace` from the Cargo manifest directory and checks for nonempty `<program>.so` and `<program>-keypair.json` files for every program. Output defaults to Cargo's target directory under `deploy/`; `--sbf-out-dir` takes precedence over `SBF_OUT_PATH`.
3. It runs `<manager> run build` once from the package directory with `JUGGLER_SBF_OUT_DIR` set to the absolute asset directory. The script can orchestrate workspace packages. Calling `juggler build` again from the script is an error.

### Package manager detection

Juggler detects the package manager and checks that it is on `PATH` before validating the Cargo manifest or running any Cargo commands.

From the selected package directory, Juggler checks each directory up to and including the nearest Git root (otherwise the filesystem root). In each directory, `packageManager` in `package.json` wins over lockfiles. Use a name or versioned declaration such as `"packageManager": "pnpm@10.12.1"`. Version management stays with your tooling.

| Manager | Recognized lockfiles |
| --- | --- |
| npm | `package-lock.json`, `npm-shrinkwrap.json` |
| pnpm | `pnpm-lock.yaml` |
| Bun | `bun.lock`, `bun.lockb` |
| Yarn | `yarn.lock` |

The nearest signal wins. Missing signals, unsupported declarations and conflicting lockfiles in the same directory without a declaration are errors. Set `packageManager` in the selected package to resolve ambiguity.

## Run from source

`rust-toolchain.toml` pins Rust 1.98.1, the minimum version in `Cargo.toml`.

With [Rust and Cargo](https://rustup.rs/) installed, run these from the project directory:

```sh
cargo run -q             # Show available commands
cargo run -q -- build --help
cargo run -q -- dev      # Placeholder for development mode
```

## Install and run

```sh
cargo install --path .
juggler
juggler build
juggler dev
```

`juggler dev` is a placeholder.
