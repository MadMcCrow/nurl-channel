#!/usr/bin/env bash
# Offline test: local bare git repo (file://) + local http "channel" server
# Needs: nurl-channel, nix (nurl calls it), git, nix-prefetch-git, python3, tar, xz
# In a sandbox, point NIX_REMOTE at a private store (see flake.nix)
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
. "$HERE/lib.sh"

REPO="$WORK/repo.git"
SRC="$WORK/src"
WWW="$WORK/www"
SERVER_PID=""
trap '[ -n "$SERVER_PID" ] && kill "$SERVER_PID" 2>/dev/null' EXIT

# --- fixtures: git -----------------------------------------------------------
git init -q --bare -b main "$REPO"
git init -q -b main "$SRC"
git -C "$SRC" config user.name test
git -C "$SRC" config user.email test@example.com
git -C "$SRC" remote add origin "$REPO"

commit() {
  echo "$1" > "$SRC/file"
  git -C "$SRC" add file
  git -C "$SRC" commit -q -m "$1"
  git -C "$SRC" push -q origin main
  git -C "$SRC" rev-parse HEAD
}
REV1=$(commit one)

# --- fixtures: channel -------------------------------------------------------
# two releases, so we can simulate the channel moving
for n in 1 2; do
  dir="$WWW/releases/$n"
  src="$WORK/tarsrc$n"
  mkdir -p "$dir" "$src"
  echo "{ release = $n; }" > "$src/default.nix"
  tar -C "$src" --sort=name --mtime=@0 --owner=0 --group=0 -cJf "$dir/nixexprs.tar.xz" .
done
echo 1 > "$WWW/current"

python3 "$HERE/server.py" "$WWW" "$WORK/port" &
SERVER_PID=$!
for _ in $(seq 1 50); do
  [ -s "$WORK/port" ] && break
  sleep 0.1
done
if [ ! -s "$WORK/port" ]; then
  fail "local http server did not start"
  finish
fi
PORT=$(cat "$WORK/port")
CHANNEL_URL="http://127.0.0.1:$PORT/channel/nixexprs.tar.xz"
echo "fixtures: git=file://$REPO channel=$CHANNEL_URL"

# --- add ---------------------------------------------------------------------
run 0 add localgit git "file://$REPO" main
run 0 add localchan channel "$CHANNEL_URL"
expect_file "$OUT/sources.json"

# --- first update ------------------------------------------------------------
run 0 check
run 3 check --exit-code
run 0 update
expect_file "$OUT/localgit.nix"
expect_file "$OUT/localchan.nix"
expect_grep "$REV1" "$OUT/localgit.nix"
expect_grep "releases/1/nixexprs.tar.xz" "$OUT/localchan.nix"
run 0 check --exit-code
run 0 update

# --- upstream moves ----------------------------------------------------------
REV2=$(commit two)
echo 2 > "$WWW/current"
run 3 check --exit-code
run 0 update
expect_grep "$REV2" "$OUT/localgit.nix"
expect_grep "releases/2/nixexprs.tar.xz" "$OUT/localchan.nix"
run 0 check --exit-code

# --- error paths -------------------------------------------------------------
run 1 check does-not-exist
run 1 update does-not-exist
run 1 add localgit git "file://$REPO" main      # duplicate name
run 1 add "bad/name" git "file://$REPO" main    # invalid name
# a source that cannot be fetched: add works, update reports a partial failure
run 0 add broken git "file://$WORK/nope.git" main
run 1 update broken

finish
