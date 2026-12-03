#!/bin/bash
set -euo pipefail
set +x
umask 077
if [[ $EUID != 0 || ! -t 0 ]]; then
  printf 'Run this script with sudo in an interactive terminal.\n' >&2
  exit 1
fi
destination=/home/vozen/vozen-helper-rust/shared/ticket-ai.env
if [[ -e "$destination" || -L "$destination" ]]; then
  printf 'The credential file already exists. No changes made.\n' >&2
  exit 1
fi
read -rsp 'Discord token for Vozen Support Assistant: ' discord_token
printf '\n'
if [[ ! "$discord_token" =~ ^[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$ ]]; then
  printf 'Invalid Discord token format. No file written.\n' >&2
  exit 1
fi
scratch=$(mktemp /home/vozen/vozen-helper-rust/shared/.ticket-ai.env.XXXXXXXX)
trap 'rm -f -- "$scratch"' EXIT
printf 'HELPER_TICKET_AI_DISCORD_TOKEN=%s\n' "$discord_token" > "$scratch"
unset discord_token
ln -- "$scratch" "$destination"
printf 'Saved the Discord token in the protected service environment.\n'
