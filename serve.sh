#!/usr/bin/env bash
# Sert un mini-jeu en local (PC + téléphones du même Wi-Fi).
# Usage : ./serve.sh [nom-du-jeu] [port]
set -euo pipefail
cd "$(dirname "$0")"

JEU="${1:-tri-potions}"
PORT="${2:-8137}"
IP="$(ipconfig getifaddr en0 2>/dev/null || hostname -I 2>/dev/null | awk '{print $1}' || true)"

echo "PC        : http://localhost:$PORT"
[ -n "$IP" ] && echo "Téléphone : http://$IP:$PORT  (même Wi-Fi)"
exec python3 -m http.server "$PORT" --bind 0.0.0.0 --directory "jeux/$JEU/web"
