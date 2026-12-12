#!/usr/bin/env bash
# Play Classic Futbol on this computer, no Vercel: one command sets up what is missing, starts the
# game server and opens the game in your browser. Ctrl+C stops it.
#
#   scripts/play-local.sh            play the engine that is checked in (no Rust needed)
#   scripts/play-local.sh --build    rebuild the match engine from sim/ first (installs Rust if missing)
#   scripts/play-local.sh --port 9000 --no-open --lan
#
# --lan lets other devices on your network open the game (prints the address).
# What it installs when missing: uv (Python and the server's packages, into your user folder) and,
# only with --build, Rust with the WebAssembly target. Nothing needs admin rights.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PORT=8800
BUILD=0
OPEN=1
BIND=127.0.0.1
while [ $# -gt 0 ]; do
  case "$1" in
    --port) PORT="$2"; shift 2 ;;
    --build) BUILD=1; shift ;;
    --no-open) OPEN=0; shift ;;
    --lan) BIND=0.0.0.0; shift ;;
    -h|--help) sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
  esac
done

say() { printf '\033[1;32m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m!!\033[0m %s\n' "$*"; }
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"

# 1. uv: runs the Python game server with its own Python and packages.
if ! command -v uv >/dev/null 2>&1; then
  say "Installing uv (Python package manager, into ~/.local/bin)"
  curl -LsSf https://astral.sh/uv/install.sh | sh
  export PATH="$HOME/.local/bin:$PATH"
fi

# 2. Rust, only when rebuilding the engine, or when it is already installed (for the replay checker).
if [ "$BUILD" = 1 ] && ! command -v cargo >/dev/null 2>&1; then
  say "Installing Rust (rustup, into ~/.cargo)"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi
if [ "$BUILD" = 1 ]; then
  say "Building the match engine (WebAssembly)"
  rustup target add wasm32-unknown-unknown >/dev/null
  (cd "$ROOT/sim" && cargo build --release -p psfc-wasm --target wasm32-unknown-unknown)
  cp "$ROOT/sim/target/wasm32-unknown-unknown/release/psfc_wasm.wasm" "$ROOT/host/psfc_host/web/static/wasm/psfc_wasm.wasm"
fi
REPLAY_BIN="$ROOT/sim/target/release/psfc-replay"
if command -v cargo >/dev/null 2>&1; then
  if [ "$BUILD" = 1 ] || [ ! -x "$REPLAY_BIN" ]; then
    say "Building the replay checker (first time takes a few minutes)"
    (cd "$ROOT/sim" && cargo build --release -p psfc-replay)
  fi
elif [ ! -x "$REPLAY_BIN" ]; then
  warn "No Rust installed: matches play fine, but season results cannot be verified. Run with --build once to set it up."
fi

# 3. A free port.
port_busy() { (exec 3<>"/dev/tcp/127.0.0.1/$1") 2>/dev/null; }
tries=0
while port_busy "$PORT"; do
  tries=$((tries + 1))
  [ "$tries" -gt 20 ] && { echo "no free port near $PORT" >&2; exit 1; }
  PORT=$((PORT + 1))
done

# 4. Start the server (local database in .local/, not /tmp, so your season survives a restart).
mkdir -p "$ROOT/.local"
export PSFC_DB_PATH="${PSFC_DB_PATH:-$ROOT/.local/psfc_world.db}"
[ -x "$REPLAY_BIN" ] && export PSFC_REPLAY_BIN="$REPLAY_BIN"
say "Installing the server's Python packages"
(cd "$ROOT/host" && uv sync --quiet)
say "Starting the game server on port $PORT"
(cd "$ROOT/host" && exec uv run --quiet uvicorn psfc_host.api.app:app --host "$BIND" --port "$PORT" --log-level warning) &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM

URL="http://127.0.0.1:$PORT/"
for _ in $(seq 1 120); do
  if curl -fsS "${URL}api/health" >/dev/null 2>&1; then break; fi
  if ! kill -0 "$SERVER_PID" 2>/dev/null; then echo "the server stopped; see the messages above" >&2; exit 1; fi
  sleep 0.5
done
curl -fsS "${URL}api/health" >/dev/null 2>&1 || { echo "the server did not answer in 60 s" >&2; exit 1; }

say "Classic Futbol is running: $URL"
if [ "$BIND" = 0.0.0.0 ]; then
  LAN_IP="$( (ipconfig getifaddr en0 || hostname -I | awk '{print $1}') 2>/dev/null || true)"
  [ -n "$LAN_IP" ] && say "On other devices on your network: http://$LAN_IP:$PORT/"
fi
if [ "$OPEN" = 1 ]; then
  if command -v open >/dev/null 2>&1; then open "$URL"
  elif command -v xdg-open >/dev/null 2>&1; then xdg-open "$URL" >/dev/null 2>&1 || true
  elif command -v cmd.exe >/dev/null 2>&1; then cmd.exe /c start "$URL" >/dev/null 2>&1 || true
  fi
fi
say "Press Ctrl+C to stop."
wait "$SERVER_PID"
