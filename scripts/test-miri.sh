#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

# Query the local toolchain without auto-installing it.
components=$(RUSTUP_AUTO_INSTALL=0 rustup component list --toolchain nightly --installed 2>/dev/null) || components=
if ! printf '%s\n' "$components" | grep -q '^miri-' ||
   ! printf '%s\n' "$components" | grep -qx 'rust-src'; then
    rustup toolchain install nightly --component miri --component rust-src
fi

export MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-backtrace=full"
export RUSTFLAGS=""
exec cargo +nightly miri test --workspace "$@"
