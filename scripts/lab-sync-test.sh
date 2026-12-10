#!/usr/bin/env bash
# Two-device sync test on a lab host: device A and device B share only a mailbox folder.
# Run on each device in turn as instructed; needs `nero` on PATH and MAILBOX set to the shared
# folder. Everything is synthetic: the runbook is fixtures/synthetic/db-migration.yaml.
set -euo pipefail
: "${MAILBOX:?set MAILBOX to the shared mailbox folder}"
# Run id and device id are passed through a sibling folder: the mailbox holds only mailbox files.
SHARE="${SHARE:-$MAILBOX.share}"; mkdir -p "$MAILBOX" "$SHARE"
REPO="${REPO:-/opt/nerorun}"
# Lab containers have no OS credential store (Secret Service): keep the keys in files there.
export NERO_KEY_STORE="${NERO_KEY_STORE:-file}"
WS="${WS:-$HOME/nero-lab}"
step="${1:?usage: $0 b0|a1|b1|a2|b2|check}"
mkdir -p "$WS" && cd "$WS"
case "$step" in
  a1) # A creates the run, invites B, starts a step, publishes.
      nero init >/dev/null 2>&1 || true
      cp "$REPO/fixtures/synthetic/db-migration.yaml" migration.yaml
      run=$(nero run start migration.yaml --quiet); echo "$run" > "$SHARE/run-id"
      nero run invite "$run" "$(cat "$SHARE/b-device")" --mailbox-key "$(cat "$SHARE/b-mailbox-key")"
      nero step start "$run" freeze
      nero step pass "$run" freeze --note "freeze announced on A"
      nero sync "$MAILBOX" ;;
  b0) nero init >/dev/null 2>&1 || true; nero whoami > "$SHARE/b-device"; nero whoami --mailbox-key > "$SHARE/b-mailbox-key" ;;
  b1) # B receives, works offline on the next step, publishes.
      nero sync "$MAILBOX"; run=$(cat "$SHARE/run-id")
      nero step start "$run" backup
      nero step pass "$run" backup --note "backup taken on B"
      nero sync "$MAILBOX" ;;
  a2) # A, meanwhile, recorded a note on the same step: a real fork, then sync.
      run=$(cat "$SHARE/run-id")
      nero note "$run" --step backup "A saw backup start" || true
      nero sync "$MAILBOX" ;;
  b2) nero sync "$MAILBOX" ;;
  check) run=$(cat "$SHARE/run-id"); nero run verify "$run"; nero run status "$run"
         nero run report "$run" | tail -8 ;;
esac
