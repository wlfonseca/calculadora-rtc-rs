#!/bin/sh
# Uso: rodar-lote.sh <lote>  (precisa de CASOS, SAIDA e SCRATCH exportados)
set -e
LOTE=$1
K=~/.ssh/whaticket_deploy_tmp
H=root@168.119.180.123
G=$(dirname "$0")
TMP=$(mktemp -d)
node "$G/lote.js" montar "$CASOS" "$LOTE" "$TMP/run.js"
scp -q -i $K "$TMP/run.js" $H:/tmp/rtc-corpus-run.js
set +e
ssh -i $K $H 'docker exec -i deploy-nfse-prod-a-1 node - < /tmp/rtc-corpus-run.js > /tmp/rtc-corpus-out.jsonl; echo exit=$?'
set -e
scp -q -i $K $H:/tmp/rtc-corpus-out.jsonl "$TMP/out.jsonl"
ssh -i $K $H 'rm -f /tmp/rtc-corpus-run.js /tmp/rtc-corpus-out.jsonl'
cp "$TMP/out.jsonl" "$SCRATCH/lote-$LOTE.jsonl"
node "$G/lote.js" gravar "$CASOS" "$LOTE" "$TMP/out.jsonl" "$SAIDA"
rm -rf "$TMP"
