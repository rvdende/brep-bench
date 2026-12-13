# tick WHAT LOG COMMAND…: COMMAND, its output into LOG; on a terminal, the time so far and where the log has got to
tick() {
  local what=$1 log=$2 t=$SECONDS p= r; shift 2; : > "$log"
  clock() { printf '%d:%02d' $(((SECONDS - t) / 60)) $(((SECONDS - t) % 60)); }
  if [ -t 2 ]; then
    while kill -0 $$ 2>/dev/null; do
      l=$(grep -oE '\[[0-9]+/[0-9]+\].*' "$log" 2>/dev/null | tail -1 2>/dev/null); [ -n "$l" ] || l=$(tail -n 1 "$log" 2>/dev/null | tr -s ' ')
      l="$what $(clock)  $l"; printf '\r\033[K%s' "${l:0:$(($(tput cols) - 1))}" >&2; sleep 1
    done 9>&- & p=$!
  fi
  "$@" > "$log" 2>&1 < /dev/null; r=$?
  [ -z "$p" ] || { kill $p; wait $p 2>/dev/null; printf '\r\033[K%s %s%s\n' "$what" "$(clock)" "$([ $r = 0 ] || echo "  FAILED ($r), see $log")" >&2; }
  [ $r != 130 ] || exit 130  # Ctrl-C ends the script, and not this step alone
  return $r
}
