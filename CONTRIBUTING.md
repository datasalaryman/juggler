# Contributing to Juggler

## Locating manifests

Run this command from the directory you want to search. It lists `Cargo.toml` and `package.json` files in a tree labeled by project or workspace. It requires Bash and Python 3.11+.

```sh
curl -fsSL https://raw.githubusercontent.com/datasalaryman/juggler/main/scripts/manifest-tree.sh | bash -s --
```

To search a specific directory, append its path after `--`, for example `-- examples`. The script skips `.git`, `node_modules`, and `target`.
