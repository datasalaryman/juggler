#!/usr/bin/env bash
set -eu

if (( $# > 1 )) || [[ ! -d ${1-.} ]]; then
    echo "Usage: $0 [directory]" >&2
    exit 2
fi

# Use standard-library parsers so comments and nested keys don't affect labels.
exec python3 - "${1-.}" <<'PY'
import json
import os
import sys
from pathlib import Path

if sys.version_info < (3, 11):
    sys.exit('manifest-tree requires Python 3.11 or newer')
import tomllib

def classify(path):
    try:
        with path.open('rb') as source:
            if path.name == 'Cargo.toml':
                data = tomllib.load(source)
                if 'workspace' in data:
                    return 'workspace + project' if 'package' in data else 'workspace'
                return 'project' if 'package' in data else 'unknown'
            data = json.load(source)
            if not isinstance(data, dict):
                return 'invalid'
            if 'workspaces' in data or path.with_name('pnpm-workspace.yaml').is_file():
                return 'workspace'
            return 'project'
    except (OSError, ValueError):
        return 'invalid or unreadable'

def display(tree, prefix=''):
    for index, name in enumerate(sorted(tree)):
        last = index == len(tree) - 1
        line = prefix + ('└── ' if last else '├── ') + name
        value = tree[name]
        if isinstance(value, dict):
            print(line)
            display(value, prefix + ('    ' if last else '│   '))
        else:
            print(f'{line} [{value}]')

root = Path(sys.argv[1])
tree = {}
for directory, dirs, files in os.walk(root, onerror=sys.exit):
    dirs[:] = [d for d in dirs if d not in {'node_modules', 'target', '.git'}]
    for name in {'Cargo.toml', 'package.json'}.intersection(files):
        node = tree
        for part in Path(directory).relative_to(root).parts:
            node = node.setdefault(part, {})
        node[name] = classify(Path(directory) / name)

print(root)
display(tree)
PY
