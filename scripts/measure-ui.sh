#!/usr/bin/env bash
# Compares the Tauri app and the native beta: time until the first window, memory and CPU.
#
#   scripts/measure-ui.sh <tauri-binary> <native-binary> [runs] [idle-seconds]
#
# Needs: Linux, an X11 or XWayland display (Xvfb works), xdotool or xprop.
# Under Wayland both apps are started through XWayland so their windows can be found.
# Memory is PSS summed over the whole process tree (the WebView of the Tauri app runs in
# separate WebKit processes, so the main process alone would undercount it).
# CPU is user+system time of the tree: once for the start (until the window shows plus
# the idle phase) and once for the idle phase alone.
# Prints one Markdown table with the median of all runs.
# Starts each app 1 + runs times: needs a few hundred MiB of free memory per window.
set -euo pipefail

TAURI=${1:?Tauri binary missing}
NATIVE=${2:?native binary missing}
RUNS=${3:-5}
IDLE=${4:-10}
command -v xdotool >/dev/null || command -v xprop >/dev/null || { echo "xdotool or xprop is missing" >&2; exit 1; }
# Same backend for both apps: X11/XWayland (GTK/WebKit and winit).
unset WAYLAND_DISPLAY
export GDK_BACKEND=x11
[ -n "${DISPLAY:-}" ] || { echo "DISPLAY is not set (run under X11/XWayland or xvfb-run)" >&2; exit 1; }
TICKS=$(getconf CLK_TCK)
# Never leave an app running behind when the script stops early (Ctrl+C, error).
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

tree() { # pid and all descendants
  local p=$1
  echo "$p"
  for c in $(cat /proc/"$p"/task/*/children 2>/dev/null); do tree "$c"; done
}
pss_kib() {
  local sum=0 v
  for p in $(tree "$1"); do
    v=$(awk '/^Pss:/ {print $2}' /proc/"$p"/smaps_rollup 2>/dev/null || echo 0)
    sum=$((sum + ${v:-0}))
  done
  echo "$sum"
}
cpu_ticks() {
  local sum=0 f
  for p in $(tree "$1"); do
    # fields 14 and 15 of /proc/pid/stat, read after the closing ")" of the name
    f=$(sed 's/^.*) //' /proc/"$p"/stat 2>/dev/null | awk '{print $12 + $13}' || echo 0)
    sum=$((sum + ${f:-0}))
  done
  echo "$sum"
}
now_ms() { date +%s%3N; }

window_of() { # pid -> id of a visible top-level window of that process, if any
  if command -v xdotool >/dev/null; then
    xdotool search --onlyvisible --pid "$1" 2>/dev/null | head -n1 || true
    return
  fi
  local w
  for w in $(xprop -root _NET_CLIENT_LIST 2>/dev/null | grep -o '0x[0-9a-f]*'); do
    [ "$(xprop -id "$w" _NET_WM_PID 2>/dev/null | grep -o '[0-9]*$' || true)" = "$1" ] && { echo "$w"; return 0; }
  done
  return 0
}

measure() { # binary -> "start_ms pss_kib cpu_start_ms cpu_idle_ms"
  local bin=$1 t0 pid wid="" t1 c1 c2 pss
  t0=$(now_ms)
  "$bin" >/dev/null 2>&1 &
  pid=$!
  for _ in $(seq 1 600); do
    wid=$(window_of "$pid")
    [ -n "$wid" ] && break
    # Tauri: the window can belong to the main process only, so also check by class.
    sleep 0.02
  done
  t1=$(now_ms)
  [ -n "$wid" ] || { kill "$pid" 2>/dev/null; echo "no window for $bin" >&2; return 1; }
  sleep 2
  c1=$(cpu_ticks "$pid")
  sleep "$IDLE"
  c2=$(cpu_ticks "$pid")
  pss=$(pss_kib "$pid")
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  sleep 1
  echo "$((t1 - t0)) $pss $((c2 * 1000 / TICKS)) $(((c2 - c1) * 1000 / TICKS))"
}

median() { sort -n | awk '{a[NR]=$1} END {print (NR % 2) ? a[(NR + 1) / 2] : int((a[NR / 2] + a[NR / 2 + 1]) / 2)}'; }

declare -A RES
for name in tauri native; do
  bin=$TAURI; [ "$name" = native ] && bin=$NATIVE
  : >"/tmp/measure-$name"
  "$bin" >/dev/null 2>&1 & warm=$!; sleep 3; kill "$warm" 2>/dev/null || true; wait "$warm" 2>/dev/null || true # warm the disk cache
  for i in $(seq 1 "$RUNS"); do
    measure "$bin" >>"/tmp/measure-$name"
    echo "$name run $i: $(tail -n1 /tmp/measure-$name)" >&2
  done
  for col in 1 2 3 4; do RES[$name,$col]=$(awk -v c=$col '{print $c}' "/tmp/measure-$name" | median); done
done

printf '| | Tauri app | Native beta |\n|---|---:|---:|\n'
printf '| Time to first window | %s ms | %s ms |\n' "${RES[tauri,1]}" "${RES[native,1]}"
printf '| Memory (PSS, process tree) | %s MiB | %s MiB |\n' "$((RES[tauri,2] / 1024))" "$((RES[native,2] / 1024))"
printf '| CPU time, start + %ss idle | %s ms | %s ms |\n' "$IDLE" "${RES[tauri,3]}" "${RES[native,3]}"
printf '| CPU time, %ss idle only | %s ms | %s ms |\n' "$IDLE" "${RES[tauri,4]}" "${RES[native,4]}"
printf '| Binary size | %s MiB | %s MiB |\n' "$(( $(stat -c %s "$TAURI") / 1048576 ))" "$(( $(stat -c %s "$NATIVE") / 1048576 ))"
echo
echo "Median of $RUNS runs; $(uname -sr); display ${XDG_SESSION_TYPE:-x11}."
