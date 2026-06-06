#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required but was not found in PATH."
  exit 1
fi

if [[ -z "${DATABASE_URL:-}" ]]; then
  echo "DATABASE_URL must be set before running this script."
  echo "Example: export DATABASE_URL=postgres://postgres:postgres@localhost:5432/tasks"
  exit 1
fi

if ! cargo sqlx --help >/dev/null 2>&1; then
  echo "sqlx-cli is required. Install it with:"
  echo "cargo install sqlx-cli --no-default-features --features postgres"
  exit 1
fi

cargo sqlx prepare -- --bin backend
echo ".sqlx metadata updated. Commit the .sqlx directory."
