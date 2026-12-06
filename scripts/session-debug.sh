#!/usr/bin/env bash
set -u

cd "$(dirname "$0")/.."
OUT=/tmp/ttl-session-debug.txt
URL="${TTL_SESSIOND_URL:-http://127.0.0.1:8788}"

{
    echo "# ttl-session debug"
    date -Is
    echo
    echo "## system"
    uname -a
    echo "DISPLAY=${DISPLAY:-<unset>} WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-<unset>} XDG_SESSION_TYPE=${XDG_SESSION_TYPE:-<unset>}"
    echo "TTL_SESSIOND_URL=$URL"
    echo "TTL_SESSIOND_TOKEN=$(if [ -n "${TTL_SESSIOND_TOKEN:-}" ]; then echo set; else echo unset; fi)"
    echo
    echo "## binaries"
    ls -l target/debug/ttl-sessiond target/debug/ttl-host-wry 2>&1
    echo
    echo "## processes"
    pgrep -af 'target/debug/ttl-sessiond|target/debug/ttl-host-wry' 2>&1 || echo "no ttl processes"
    echo
    echo "## health"
    curl -sS --max-time 3 -w '\nhttp=%{http_code}\n' "$URL/healthz" 2>&1 || true
    echo
    echo "## recent daemon log"
    if [ -f /tmp/ttl-sessiond-demo.log ]; then
        tail -80 /tmp/ttl-sessiond-demo.log
    else
        echo "no /tmp/ttl-sessiond-demo.log"
    fi
    echo
    echo "## direct host probe"
    tmp=$(mktemp -d /tmp/ttl-host-debug.XXXXXX)
    timeout 35 target/debug/ttl-host-wry comments \
        "$tmp/profile" 7706387837360311573 naveedanjum9106 0 \
        > "$tmp/out.json" 2> "$tmp/err.txt"
    code=$?
    echo "exit=$code"
    if [ -s "$tmp/err.txt" ]; then
        echo "stderr:"
        cat "$tmp/err.txt"
    fi
    python3 - "$tmp/out.json" <<'PY' 2>&1
import json,sys
try:
    data=json.load(open(sys.argv[1]))
    body=data.get('body','')
    print(f"host_status={data.get('status')} body_length={len(body)}")
    if body:
        try:
            inner=json.loads(body)
            print('api_status_code=', inner.get('status_code'), sep='')
            print('api_total=', inner.get('total'), sep='')
            print('api_has_more=', inner.get('has_more'), sep='')
            print('api_comment_count=', len(inner.get('comments') or []), sep='')
        except Exception as exc:
            print('body_json_parse_error=', exc, sep='')
except Exception as exc:
    print('host_output_parse_error=', exc, sep='')
PY
    echo
    echo "debug file: $OUT"
} 2>&1 | tee "$OUT"
