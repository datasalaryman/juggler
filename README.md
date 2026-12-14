# Juggler

Juggler builds Solana programs and runs a JavaScript package's `build` script once all program assets are ready.

## Build a project

Install Cargo, `cargo-build-sbf`, your package manager and project dependencies first. Run from the directory containing `Cargo.toml` and `package.json`, or select the manifests explicitly:

```sh
juggler build --dry-run
juggler build
juggler build --manifest-path contracts/Cargo.toml --package-path frontend/package.json --sbf-out-dir artifacts
```

`juggler build [directory]` looks for `package.json` in the selected directory (default: current directory). It checks `Cargo.toml`, then `program/Cargo.toml`. If neither exists, it fails before build validation; use `--manifest-path` to select another location. Relative manifest paths use the selected directory; `--sbf-out-dir` stays relative to the invocation directory. `--dry-run` checks prerequisites, queries `cargo metadata` and prints the plan without compiling or running package scripts.

1. Juggler requires a standalone Cargo package or workspace with at least one `cdylib` program and a nonempty `scripts.build` in the selected `package.json`.
2. By default it runs `cargo build-sbf --workspace`. With `--programs`, it builds only the selected member manifests. It checks for nonempty `<program>.so` and `<program>-keypair.json` files for each selected program. Output defaults to Cargo's target directory under `deploy/`; `--sbf-out-dir` takes precedence over `SBF_OUT_PATH`.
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

## Web app with a nested Solana workspace

Run `scripts/manifest-tree.sh /path/to/templates` on [Solana templates](https://github.com/solana-foundation/templates/tree/40c277c) and compare with `scripts/manifest-tree.sh examples/layouts`. Three projects pair a web build with a local Solana program. All use a root `package.json` and an `anchor/Cargo.toml` workspace containing `programs/*`.

| Template | Program | Web build |
| --- | --- | --- |
| `kit/nextjs-anchor` | `vault` | `next build` |
| `kit/react-vite-anchor` | `vault` | `tsc -b && vite build` |
| `community/merkle-airdrop` | `solana-distributor` | `next build` |

The [Anchor fixture](examples/layouts/anchor-app) needs Node 24, Bun 1.4.2 and `cargo-build-sbf`. Its `package.json`, Cargo workspace and `programs/` directory share the fixture root. It intentionally has no `Anchor.toml` and uses `anchor-lang` v1. From the repository root:

```sh
(cd examples/layouts/anchor-app && bun install --frozen-lockfile)
cargo run -- build examples/layouts/anchor-app
```

Juggler builds the SBF program. The Bun package build generates the Anchor IDL directly through Cargo, generates a Codama client in `src/generated`, then bundles it with Vite. The program's only instruction invokes the SPL Memo program with `Hello, Solana!`. This build-only fixture has no validator or integration tests; run `bun run preview` from the fixture directory to view the generated program address.

## Multiple programs and web apps

`examples/layouts/multi-app` is a synthetic example. Its Cargo workspace builds `vault` and `rewards` together. The root npm script runs `npm run build --workspaces` so both `admin` and `store` read the same program assets and generate their own `dist/index.html`.

```sh
# Both programs, both apps
cargo run -- build examples/layouts/multi-app
# Both programs, admin only
cargo run -- build examples/layouts/multi-app --package-path apps/admin/package.json
# Vault only, admin only
cargo run -- build examples/layouts/multi-app --programs vault --package-path apps/admin/package.json
# Explicit list, both apps
cargo run -- build examples/layouts/multi-app --programs vault,rewards
```

Use `--dry-run` to list program target names. `--programs` accepts comma-separated names, ignores duplicates and rejects unknown names before compilation. Web scripts receive the selected names in `JUGGLER_PROGRAMS` (comma-separated). Earlier builds may have left other assets in the output directory.

`--package-path` selects the web script. Keep the project directory at the workspace root so Juggler can find `program/Cargo.toml`.

## Install and run

```sh
cargo install --path .
juggler
juggler build
juggler dev
```

`juggler dev` is a placeholder.
