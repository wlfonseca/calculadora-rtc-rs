#!/usr/bin/env bash
# Envia o repositório para a VM de build, roda os testes (inclusive a paridade dos dados abertos) e
# compila o binário estático de release, com o SQLite reduzido e, para comparar o tamanho, sem a redução.
# Não há Rust no Mac: tudo compila na VM.
#
#   RTC_REMOTE_DIR  (obrigatória) pasta do código na VM, ex.: /root/rtc-dados
#   RTC_REF_DB      banco de referência (calculadora-pro-V0059.db). Vai para /root/rtc-ref/ na VM, fora da pasta
#                   do código (o rsync --delete apagaria). Padrão: ~/repositorios/cw2/referencia-db/calculadora-pro-V0059.db
#   RTC_BUILD_VM, RTC_BUILD_KEY  destino e chave SSH
set -euo pipefail

VM="${RTC_BUILD_VM:-root@49.13.80.57}"
KEY="${RTC_BUILD_KEY:-$HOME/.ssh/whaticket_deploy_tmp}"
DEST="${RTC_REMOTE_DIR:?defina RTC_REMOTE_DIR (pasta do código na VM, ex.: /root/rtc-dados)}"
REF_DB="${RTC_REF_DB:-$HOME/repositorios/cw2/referencia-db/calculadora-pro-V0059.db}"
REF_SHA=402be3b4b82109d5b84abc001ea9380341a1185bc8cd830d36675d1d39720ff4
REF_DIR=/root/rtc-ref
TARGET=x86_64-unknown-linux-musl
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SSH=(ssh -i "$KEY" -o BatchMode=yes -o StrictHostKeyChecking=accept-new)

# shellcheck source=scripts/sqlite-flags.sh
source "$ROOT/scripts/sqlite-flags.sh"

rsync -az --delete --exclude target/ --exclude target-completo/ --exclude .git/ --exclude '*.db' -e "${SSH[*]}" "$ROOT/" "$VM:$DEST/"

if [ -f "$REF_DB" ]; then
  "${SSH[@]}" "$VM" "mkdir -p $REF_DIR"
  rsync -az --ignore-existing -e "${SSH[*]}" "$REF_DB" "$VM:$REF_DIR/"
  DBREMOTO="$REF_DIR/$(basename "$REF_DB")"
  "${SSH[@]}" "$VM" "echo '$REF_SHA  $DBREMOTO' | sha256sum -c -"
else
  echo "AVISO: banco de referência não encontrado em $REF_DB (defina RTC_REF_DB): a paridade NÃO será executada" >&2
  DBREMOTO=""
fi

# Paridade com o SQLite reduzido (é o que vai para produção) e com os testes visíveis (--show-output).
"${SSH[@]}" "$VM" "set -euo pipefail; source ~/.cargo/env; cd $DEST
export LIBSQLITE3_FLAGS='$RTC_SQLITE_FLAGS'
export CC_x86_64_unknown_linux_musl=musl-gcc
export RTC_DB='$DBREMOTO'
export RTC_EXIGIR_DB=$([ -n "$DBREMOTO" ] && echo 1 || echo 0)
cargo test -j 3 -- --show-output
cargo build --release --target $TARGET -j 3
BIN=target/$TARGET/release/calculadora-rtc
echo \"binário (SQLite reduzido): \$(stat -c %s \$BIN) bytes\"
file \$BIN || true
\$BIN --version
unset LIBSQLITE3_FLAGS
CARGO_TARGET_DIR=target-completo cargo build --release --target $TARGET -j 3
echo \"binário (SQLite completo, flags padrão da crate): \$(stat -c %s target-completo/$TARGET/release/calculadora-rtc) bytes\""
