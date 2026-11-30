#!/usr/bin/env bash
# Replace a plugin in a fresh staging directory and restart the unchanged host.
set -euo pipefail
cd "$(dirname "$0")/../.."
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cargo build --release --locked --target-dir target -p price-host -p price-markup
host_files=("$stage/price-host")
if [[ "${1:-}" == "--shared-host" ]]; then
    cc -O2 -fPIE -pie tools/launcher.c -ldl -o "$stage/price-host"
    # Startup errors must return status 1, before any application entry is called.
    status=0
    "$stage/price-host" > "$stage/missing-image.txt" 2>&1 || status=$?
    test "$status" = 1
    cp target/release/libprice_markup.so "$stage/price-host.so"
    status=0
    "$stage/price-host" > "$stage/missing-entry.txt" 2>&1 || status=$?
    test "$status" = 1
    cp target/release/libprice_host.so "$stage/price-host.so"
    host_files+=("$stage/price-host.so")
else
    cp target/release/price-host "$stage/price-host"
fi
cp target/release/libprice_markup.so "$stage/rule.so"
sha256sum "${host_files[@]}" > "$stage/host.sha256"
first=$("$stage/price-host" 100 "$stage/rule.so" 7)
test "$first" = 107
# Resolve the paired image from the executable, independent of the working directory.
from_path=$(cd / && PATH="$stage:$PATH" price-host 100 "$stage/rule.so" 7)
test "$from_path" = 107
ln -s "$stage/price-host" "$stage/price-link"
linked=$(cd / && "$stage/price-link" 100 "$stage/rule.so" 7)
test "$linked" = 107
status=0
"$stage/price-host" 100 "$stage/missing.so" 7 > "$stage/error.txt" 2>&1 || status=$?
test "$status" = 1

# Compile only the second implementation, then publish it under the same filename.
cargo build --release --locked --target-dir target -p price-cap
cp target/release/libprice_cap.so "$stage/rule.next"
mv "$stage/rule.next" "$stage/rule.so"
second=$("$stage/price-host" 100 "$stage/rule.so" 7)
test "$second" = 7
chain=$("$stage/price-host" 100 ./target/release/libprice_markup.so 7 "$stage/rule.so" 102)
test "$chain" = 102
sha256sum --check "$stage/host.sha256"
printf 'markup=%s replacement=%s chain=%s\n' "$first" "$second" "$chain"
