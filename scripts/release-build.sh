#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=0.1.0
if [ "$(uname -s)-$(uname -m)" != Linux-x86_64 ]; then
  echo 'This reproducibility recipe currently supports Linux x86_64 only.' >&2
  exit 1
fi
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-1797984000}"
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=/qora"$'\x1f'"-C"$'\x1f'"link-arg=-Wl,--build-id=none"
work="${QORA_RELEASE_TARGET_DIR:-$PWD/.release-build}"
mkdir -p "$work/first" "$work/second" release
for pass in first second; do
  CARGO_TARGET_DIR="$work/$pass" cargo build -p qora-cli --release --locked
done
cmp "$work/first/release/qora" "$work/second/release/qora"
stage="$work/package/qora-$version-linux-x86_64"
mkdir -p "$stage/bin"
cp "$work/first/release/qora" "$stage/bin/qora"
cp LICENSE NOTICE "$stage/"
python3 scripts/collect-rust-notices.py "$stage/third-party-notices"
printf '%s\n' 'Qora 0.1.0 experimental core CLI. Optional Node-backed commands require the source repository and QORA_HOME. See https://github.com/Qorasdk/Qora/blob/main/docs/installation.md' > "$stage/INSTALL.txt"
tar --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner -C "$work/package" -cf - "qora-$version-linux-x86_64" | gzip -n > "release/qora-$version-linux-x86_64.tar.gz"
sha256sum "release/qora-$version-linux-x86_64.tar.gz" "$work/first/release/qora" > release/SHA256SUMS
python3 - "$work" <<'PY'
import hashlib,json,pathlib,subprocess,sys,datetime
root=pathlib.Path(sys.argv[1]); sha=lambda p:hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
result={'version':'0.1.0','scope':'native Linux x86_64 CLI, two independent target directories','reproducible':sha(root/'first/release/qora')==sha(root/'second/release/qora'),'binarySha256':sha(root/'first/release/qora'),'archiveSha256':sha('release/qora-0.1.0-linux-x86_64.tar.gz'),'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),'cargoLockSha256':sha('Cargo.lock'),'timestamp':datetime.datetime.now(datetime.timezone.utc).isoformat(),'published':False}
pathlib.Path('release/provenance.json').write_text(json.dumps(result,indent=2)+'\n')
pathlib.Path('reports/release').mkdir(parents=True,exist_ok=True)
pathlib.Path('reports/release/reproducibility.json').write_text(json.dumps(result,indent=2)+'\n')
PY
