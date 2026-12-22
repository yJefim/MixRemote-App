#!/bin/bash
# Entra na máquina e prepara a chave só de leitura do repositório privado. Mostra apenas a parte pública.
set -euo pipefail
IP=$(cat ~/mixremote.ip)
for _ in $(seq 20); do
  ssh -q -i ~/.ssh/mixremote -o StrictHostKeyChecking=accept-new -o ConnectTimeout=8 ubuntu@"$IP" true && break
  sleep 6
done
ssh -i ~/.ssh/mixremote ubuntu@"$IP" 'sudo bash -s' <<'R'
set -e
[ -f /root/.ssh/github ] || ssh-keygen -q -t ed25519 -N "" -C mixremote-oracle -f /root/.ssh/github
grep -E "^(PRETTY_NAME)" /etc/os-release; free -m | sed -n 2p; uname -m
echo; cat /root/.ssh/github.pub; echo
R
