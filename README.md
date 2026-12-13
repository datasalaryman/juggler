# Juggler

Juggler builds Solana programs and runs a JavaScript package's `build` script once all program assets are ready.

## Build a project

Install Cargo, `cargo-build-sbf`, your package manager and project dependencies first. Run from the directory containing `Cargo.toml` and `package.json`, or select the manifests explicitly:

```sh
juggler build --dry-run
juggler build
juggler build --manifest-path contracts/Cargo.toml --package-path frontend/package.json --sbf-out-dir artifacts
```

`juggler build [directory]` looks for `package.json` and `Cargo.toml` in the selected directory (default: current directory). If `Cargo.toml` is absent, it checks `program/Cargo.toml`. Relative manifest paths use the selected directory; `--sbf-out-dir` stays relative to the invocation directory. `--dry-run` checks prerequisites, queries `cargo metadata` and prints the plan without compiling or running package scripts.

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

## Hello Solana build matrix

With Node 24, `cargo-build-sbf` and the selected package manager on `PATH`, install dependencies once in each example you want to try. Run `npm ci`, `pnpm install`, `yarn install` or `bun install` in the matching directory under `examples/`.

Then build from the repository root:

```sh
cargo run -- build examples/npm
cargo run -- build examples/pnpm
cargo run -- build examples/yarn
cargo run -- build examples/bun
```

Or run directly from an example:

```sh
cd examples/npm
cargo run -- build
```

The [Build examples workflow](.github/workflows/build.yml) runs `juggler build` for all four examples on pull requests and pushes to `main`.

Each example has its own lockfile and links to the same [Hello Solana sources](examples/hello-solana). Cargo finds Juggler in the repository root, and Juggler finds the Solana manifest under `program/`. Each build script runs only `vite build`. Vite checks which manager ran it and reads the shared program address from `JUGGLER_SBF_OUT_DIR`.

To try the npm build, run `npm run preview` in `examples/npm/`. Connect a Wallet Standard wallet with devnet SOL for simulation. The app requests a signature for a **Hello Solana** SPL Memo without broadcasting it. By default it calls SPL Memo directly. If you deploy the generated program to devnet at its generated address, select **Use the built program** to invoke SPL Memo through it. Building requires no wallet or deployment.

## Minimal web layouts

`scripts/manifest-tree.sh examples/layouts` shows the shapes found by running the same script on [Solana templates](https://github.com/solana-foundation/templates/tree/40c277c) and inspecting the web build scripts. Native apps, CLI tools and API-only templates are excluded. The examples generate a static page with Node and need no npm install.

| Example | Representative web templates | Build target |
| --- | --- | --- |
| `anchor-app` | `kit/nextjs-anchor`, `kit/react-vite-anchor`, `community/merkle-airdrop` | `anchor/Cargo.toml` workspace, then root web script |
| `web` | `kit/react-vite`, `web3js/web3js-nextjs` | Root web script only |
| `workspace` | `kit/nextjs` (pnpm workspace marker) | Root script once, even with workspace metadata |
| `server` | `kit/axum-keychain` | Root web script; Cargo builds a host binary |
| `server/frontend` | `community/solana-blinks-axum`, `community/x402-solana-rust` | Nested web script; only the former has a Rust manifest |

The Anchor-shaped example uses a no-op SBF program to exercise the manifest layout. Run `cargo run -- build examples/layouts/anchor-app --manifest-path anchor/Cargo.toml`. This builds program assets, not Anchor IDLs or client bindings.

## Install and run

```sh
cargo install --path .
juggler
juggler build
juggler dev
```

`juggler dev` is a placeholder.
