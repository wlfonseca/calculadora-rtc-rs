#!/usr/bin/env bash
# Syncs the repository to the build VM, runs the tests and builds the static release binary.
# There is no Rust toolchain on the Mac: everything compiles on the VM.
set -euo pipefail

VM="${RTC_BUILD_VM:-root@49.13.80.57}"
KEY="${RTC_BUILD_KEY:-$HOME/.ssh/whaticket_deploy_tmp}"
DEST="${RTC_REMOTE_DIR:-/root/rtc}"
TARGET=x86_64-unknown-linux-musl
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SSH=(ssh -i "$KEY" -o BatchMode=yes -o StrictHostKeyChecking=accept-new)

rsync -az --delete --exclude target/ --exclude .git/ -e "${SSH[*]}" "$ROOT/" "$VM:$DEST/"

"${SSH[@]}" "$VM" "set -euo pipefail; source ~/.cargo/env; cd $DEST
cargo test -j 3
cargo build --release --target $TARGET -j 3
BIN=target/$TARGET/release/calculadora-rtc
ls -l \$BIN
echo \"binary size: \$(stat -c %s \$BIN) bytes\"
file \$BIN || true
\$BIN"
