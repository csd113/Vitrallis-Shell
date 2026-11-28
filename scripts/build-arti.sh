#!/bin/sh
# Standalone dependency. The bridge uses the published Arti source with a
# reviewed, separate lock, without changing its version or feature set.
set -eu
cd "$(dirname "$0")/.."
project=$(pwd)
arti_target=${1:-$(rustc -vV | sed -n 's/^host: //p')}
case "$arti_target" in *[!a-zA-Z0-9_.-]*|'') echo 'Invalid target' >&2; exit 1 ;; esac
arti_output=${2:-target/release}
arti_build_root=${VITRALLIS_ARTI_BUILD_DIR:-"$project/target/arti-build/$arti_target"}
mkdir -p "$arti_build_root"
arti_build_root=$(cd "$arti_build_root" && pwd)
# Keep the untouched publisher manifest outside the Shell Cargo workspace.
temporary=$(mktemp -d "${TMPDIR:-/tmp}/vitrallis-arti-source.XXXXXXXX")
trap 'rm -rf -- "$temporary"' 0
trap 'exit 130' INT
trap 'exit 143' TERM
curl -q -fSL --proto '=https' --proto-redir '=https' --max-redirs 3 --connect-timeout 15 \
    --max-time 120 --max-filesize 1048576 \
    https://static.crates.io/crates/arti/arti-2.7.0.crate -o "$temporary/arti.crate"
python3 - "$temporary/arti.crate" <<'PY'
import hashlib
from pathlib import Path
import sys
if hashlib.sha256(Path(sys.argv[1]).read_bytes()).hexdigest() != 'a567e05cf614b579609d958e41b54602eea6983bccfec46d1e933a45605dd813':
    raise SystemExit('Arti publisher archive SHA-256 mismatch')
PY
tar -xf "$temporary/arti.crate" -C "$temporary"
cp "$project/scripts/arti-2.7.0.Cargo.lock" "$temporary/arti-2.7.0/Cargo.lock"
cargo build --locked --release --manifest-path "$temporary/arti-2.7.0/Cargo.toml" \
    --no-default-features --features tokio,rustls-ring,compression,onion-service-client,harden,static-sqlite \
    --target "$arti_target" --target-dir "$arti_build_root" --bin arti
mkdir -p "$arti_output"
cp "$arti_build_root/$arti_target/release/arti" "$arti_output/arti"
