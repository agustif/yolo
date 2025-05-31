#!/usr/bin/env bash
set -euo pipefail

# Generate README.md for each crate in the workspace
find crates -type f -name Cargo.toml | while read -r toml; do
  crate_dir=$(dirname "$toml")
  # Extract metadata
  name=$(grep '^name =' "$toml" | head -n1 | cut -d '"' -f2)
  version=$(grep '^version =' "$toml" | head -n1 | cut -d '"' -f2)
  # description may not exist
  description_line=$(grep '^description =' "$toml" | head -n1 || true)
  if [[ -n "$description_line" ]]; then
    description=$(echo "$description_line" | cut -d '"' -f2)
  else
    description="🚧 Experimental Crab-VMM component – not for production."
  fi

  readme_file="$crate_dir/README.md"
  cat > "$readme_file" <<EOF
# $name v$version

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ This crate is experimental.** $description

## Quickstart

```bash
# Install locally
cargo install --path $crate_dir
```

## Usage

// TODO: Add usage examples for $name

## Documentation

Refer to the [project docs](../../docs/README.md) for architecture and usage details.
EOF
  echo "Generated $readme_file"
done 