#!/usr/bin/env bash
# Network test: real github repo + real nixos channel.
# Needs network access and `nix` in PATH

set -u
# shellcheck source=lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# add
run 0 add pastry git https://github.com/MadMcCrow/pastry main
run 0 add nixpkgs channel https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz
expect_file "$OUT/sources.json"

# check before any update: updates must be available
run 0 check
run 3 check --exit-code
run 0 check pastry

# update one source: it is now up to date, the other is not
run 0 update pastry
expect_file "$OUT/pastry.nix"
run 0 check pastry --exit-code
run 3 check --exit-code

# update everything
run 0 update
expect_file "$OUT/nixpkgs.nix"
expect_file "$OUT/sources.json"

# check after update: everything up to date, second update is a no-op
run 0 check --exit-code
run 0 update

# error paths
run 1 check does-not-exist
run 1 update does-not-exist
run 1 add pastry git https://github.com/MadMcCrow/pastry main   # duplicate name

finish
