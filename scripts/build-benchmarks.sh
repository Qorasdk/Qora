#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/bench-sbf}"
export QORA_NODE="${QORA_NODE:-node}"
export QORA_SBF_ARCH="${QORA_SBF_ARCH:-v3}"
case "$QORA_SBF_ARCH" in
    v0) triple=sbpf-solana-solana ;;
    v3) triple=sbpfv3-solana-solana ;;
    *) echo "QORA_SBF_ARCH must be v0 or v3" >&2; exit 1 ;;
esac
qora="$CARGO_TARGET_DIR/debug/qora"
cargo build -p qora-cli --locked
mkdir -p benchmarks/artifacts
mkdir -p benchmarks/programs/qora/build/generated
cp benchmarks/programs/qora/generated.Cargo.lock benchmarks/programs/qora/build/generated/Cargo.lock
for mode in baseline release; do
    args=(); if [ "$mode" = release ]; then args+=(--release); fi
    "$qora" build benchmarks/programs/qora/main.qora "${args[@]}"
    cmp benchmarks/programs/qora/generated.Cargo.lock benchmarks/programs/qora/build/generated/Cargo.lock
    destination="benchmarks/artifacts/qora-$mode"
    mkdir -p "$destination"
    cp benchmarks/programs/qora/build/program.{so,idl.json,manifest.json} "$destination/"
done
toolchain="${QORA_SBF_TOOLCHAIN:-solana}"
sysroot="$(rustup run "$toolchain" rustc --print sysroot)"
objcopy="$(dirname "$sysroot")/llvm/bin/llvm-objcopy"
for variant in native anchor; do
    started="$(date +%s%3N)"
    log="$QORA_SBF_TARGET_DIR/$variant-build.log"
    CARGO_TARGET_DIR="$QORA_SBF_TARGET_DIR" cargo "+$toolchain" build --locked --manifest-path "benchmarks/programs/$variant/Cargo.toml" --release --target "$triple" 2>&1 | tee "$log"
    if grep -Eiq 'stack offset of|overflows the maximum allowed frame|exceeds the max offset|stack frame size.*exceeds' "$log"; then
        echo "SBF stack limit exceeded in $variant" >&2
        exit 1
    fi
    mkdir -p "benchmarks/artifacts/$variant"
    "$objcopy" --strip-all "$QORA_SBF_TARGET_DIR/$triple/release/qora_bench_$variant.so" "benchmarks/artifacts/$variant/program.so"
    "$QORA_NODE" benchmarks/record-build.mjs "$variant" "$started" "$toolchain"
done
