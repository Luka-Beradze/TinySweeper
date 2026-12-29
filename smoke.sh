#!/usr/bin/env bash
set -euo pipefail
./target/release/TinySweeper &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
win=$(timeout 10 xdotool search --sync --onlyvisible --name '^TinySweeper$' | head -1)
xprop -id "$win" _NET_WM_ICON | grep -E '16 *x *16'
snapshot() {
    sleep 0.2
    import -window "$win" -depth 8 rgb:- | sha256sum
}
before=$(snapshot)
xdotool mousemove --window "$win" 32 88 click 3
flagged=$(snapshot)
test "$before" != "$flagged"
xdotool click 3
test "$before" = "$(snapshot)"
xdotool mousemove --window "$win" 192 248 click 1
test "$before" != "$(snapshot)"
xdotool key --window "$win" F2
test "$before" = "$(snapshot)"
echo "Icon, flag, reveal and restart checks passed"
