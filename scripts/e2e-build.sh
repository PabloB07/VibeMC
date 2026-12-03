#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="${1:-$ROOT/examples/sky-wars.paper.json}"
if [[ -n "${1:-}" && "$CONFIG" != /* ]]; then
  CONFIG="$ROOT/$CONFIG"
fi
WORK="$(mktemp -d "${TMPDIR:-/tmp}/vibemc-e2e.XXXXXX")"
PROJECT="$WORK/sky-wars"
if [ -n "${CARGO_TARGET_DIR:-}" ]; then
  case "$CARGO_TARGET_DIR" in
    /*) TARGET_DIR="$CARGO_TARGET_DIR" ;;
    *) TARGET_DIR="$ROOT/engine/rust/$CARGO_TARGET_DIR" ;;
  esac
else
  TARGET_DIR="$ROOT/engine/rust/target"
fi

cd "$ROOT/engine/rust"
echo "== compilando motor =="
cargo build -p vibemc
if [ ! -x "$TARGET_DIR/debug/vibemc" ]; then
  echo "FATAL: no se encontró el ejecutable en $TARGET_DIR/debug/vibemc" >&2
  exit 1
fi

echo "== generando proyecto en $PROJECT =="
"$TARGET_DIR/debug/vibemc" generate "$CONFIG" --out "$PROJECT"

echo "== compilando y verificando JAR =="
"$TARGET_DIR/debug/vibemc" build "$PROJECT"

echo "Proyecto E2E conservado en: $PROJECT"
