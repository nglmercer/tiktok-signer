#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

BIND="${TTL_SESSIOND_BIND:-127.0.0.1:8788}"
URL="${TTL_SESSIOND_URL:-http://$BIND}"
export TTL_SESSIOND_URL="$URL"
export TTL_HOST_WRY="${TTL_HOST_WRY:-$PWD/target/debug/ttl-host-wry}"

RESTART=0
ARGS=()
for arg in "$@"; do
    if [ "$arg" = "--restart" ]; then
        RESTART=1
    else
        ARGS+=("$arg")
    fi
done

cargo build -q -p ttl-sessiond -p ttl-host-wry -p ttl-host-remote

if [ "$RESTART" -eq 1 ]; then
    echo "restarting old ttl-sessiond/ttl-host-wry processes"
    pkill -x ttl-sessiond 2>/dev/null || true
    pkill -x ttl-host-wry 2>/dev/null || true
    sleep 1
fi

if ! curl -fsS --max-time 2 "$URL/healthz" >/dev/null 2>&1; then
    echo "starting ttl-sessiond on $BIND"
    RUST_LOG="${RUST_LOG:-info}" TTL_SESSIOND_BIND="$BIND" target/debug/ttl-sessiond \
        > /tmp/ttl-sessiond-demo.log 2>&1 &
    echo $! > /tmp/ttl-sessiond-demo.pid
    sleep 1
fi

cargo run -q -p ttl-host-remote --example session_demo -- "${ARGS[@]}"
