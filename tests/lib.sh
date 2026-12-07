# shared helpers for the nurl-channel tests (sourced, not executed)
# expects: NURL_CHANNEL_BIN (default: nurl-channel), TEST_DIR (default: mktemp)

BIN="${NURL_CHANNEL_BIN:-nurl-channel}"
WORK="${TEST_DIR:-$(mktemp -d)}"
OUT="$WORK/out"
LOG="$WORK/test.log"
failures=0

mkdir -p "$OUT"
: > "$LOG"

fail() {
  echo "FAIL: $*" | tee -a "$LOG"
  failures=$((failures + 1))
}

# run <expected-exit-code> <args...>
run() {
  local expected=$1; shift
  echo "### $BIN -c $OUT/sources.json $*" >> "$LOG"
  "$BIN" -c "$OUT/sources.json" "$@" >> "$LOG" 2>&1
  local code=$?
  echo "### exit=$code (expected $expected)" >> "$LOG"
  if [ "$code" -ne "$expected" ]; then
    fail "$* (exit $code, expected $expected)"
  else
    echo "ok:   $*"
  fi
}

# expect_file <path> : must exist and be non-empty
expect_file() {
  if [ ! -s "$1" ]; then
    fail "missing or empty: $1"
  else
    echo "ok:   found $1"
  fi
}

# expect_grep <fixed-string> <path> : file must contain the string
expect_grep() {
  if ! grep -qF -- "$1" "$2" 2>/dev/null; then
    fail "$2 does not contain: $1"
  else
    echo "ok:   $2 contains $1"
  fi
}

# expect_no_grep <fixed-string> <path> : file must NOT contain the string
expect_no_grep() {
  if grep -qF -- "$1" "$2" 2>/dev/null; then
    fail "$2 should not contain: $1"
  else
    echo "ok:   $2 does not contain $1"
  fi
}

# finish : print summary, exit with the right code
finish() {
  echo
  if [ "$failures" -ne 0 ]; then
    echo "$failures failure(s). Log ($LOG):"
    cat "$LOG"
    exit 1
  fi
  echo "all tests passed (log: $LOG)"
  exit 0
}
