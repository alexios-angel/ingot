#!/bin/sh -e
# Writes the tables again, for a new release of LLVM or after a change to instructions.toml:
#
#   crates/ingot-tables/import.sh [LLVM]
#
# LLVM is a folder with the sources, of which only llvm/include and llvm/lib/IR are needed, and
# llvm-tblgen has to be on the path. Without it, only what comes from instructions.toml is written.
cd "$(dirname "$0")/../.."
if [ -z "$1" ]; then
    exec cargo run --locked --quiet -p ingot-tables -- .
fi
include=$1/llvm/include
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
for file in Attributes Intrinsics; do
    llvm-tblgen --dump-json -I "$include" -I "$include/llvm/IR" "$include/llvm/IR/$file.td" >"$work/$file.json"
done
cargo run --locked --quiet -p ingot-tables -- --attributes "$work/Attributes.json" \
    --intrinsics "$work/Intrinsics.json" --include "$include/llvm" .
