#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)
source "$root/env.sh"
if [[ ! -f "$root/deps/dxc/dxc.exe" ]]; then
  echo "missing DirectX Shader Compiler: run ./setup.sh dlls" >&2
  exit 1
fi
args=()
while (( $# )); do
  if [[ "$1" = -I && $# -ge 2 && "$2" = /* ]]; then
    args+=(-I "$(win "$2")")
    shift 2
  else
    args+=("$1")
    shift
  fi
done
exec "$WINE_BIN" "$root/deps/dxc/dxc.exe" "${args[@]}"
