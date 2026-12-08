root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# Preserve an explicit environment switch across run.conf, while allowing the
# config file to choose the default runtime.
_larp_use_proton_env=${LARP_USE_PROTON+x}:${LARP_USE_PROTON-}
[ -f "$root/run.conf" ] && source "$root/run.conf"
if [[ $_larp_use_proton_env == x:* ]]; then LARP_USE_PROTON=${_larp_use_proton_env#x:}; fi
state=$root/local
export WINEPREFIX=$state/prefix
export WINEDEBUG=${WINEDEBUG:--all}
export WINEFSYNC=${WINEFSYNC:-1}
export GLIBC_TUNABLES=${GLIBC_TUNABLES:-glibc.pthread.rseq=0}
export VK_DRIVER_FILES=$root/deps/mesa-inst/share/vulkan/icd.d/radeon_icd.x86_64.json
export MESA_SHADER_CACHE_DIR=$state/mesa-cache
export VKD3D_SHADER_CACHE_PATH=$state/vkd3d-cache

# LARP_USE_PROTON=1 selects the repository's CachyOS build; =0 selects Wine.
# When unset, preserve the pre-switch runtime detection behavior.
PROTON_DIR=""
if [ "${LARP_USE_PROTON:-}" = 1 ]; then
  PROTON=${PROTON:-$root/deps/proton-cachyos}
  if [ ! -x "$PROTON/files/bin/wine" ]; then echo "Proton CachyOS not installed at $PROTON; run ./setup.sh proton"; exit 1; fi
  PROTON_DIR="$PROTON"
  export WINEPREFIX=$state/prefix-proton
elif [ "${LARP_USE_PROTON+x}" != x ] && [ -n "${PROTON:-}" ]; then
  if [ ! -x "$PROTON/files/bin/wine" ]; then echo "no proton at $PROTON"; exit 1; fi
  PROTON_DIR="$PROTON"
  if [ "${USE_SYSTEM_WINE:-0}" = 1 ]; then export WINEPREFIX=$state/prefix-proton; fi
elif [ "${LARP_USE_PROTON+x}" != x ] && [ "${USE_SYSTEM_WINE:-0}" != 1 ]; then
  for cand in \
    /usr/share/steam/compatibilitytools.d/proton-cachyos-slr \
    "$HOME/.local/share/Steam/compatibilitytools.d"/GE-Proton* \
    "$HOME/.local/share/Steam/steamapps/common/Proton - Experimental" \
    "$HOME/.local/share/Steam/steamapps/common"/Proton*; do
    if [ -x "$cand/files/bin/wine" ]; then
      PROTON_DIR="$cand"
      break
    fi
  done
fi

if [ -n "$PROTON_DIR" ]; then
  export PROTON_DIR
  export WINE_BIN="$PROTON_DIR/files/bin/wine"
  export WINESERVER_BIN="${PATCHED_WINESERVER:-$PROTON_DIR/files/bin/wineserver}"
  export WINE_LIB_DIR="$PROTON_DIR/files/lib/x86_64-linux-gnu"
  if [ -d "$WINE_LIB_DIR" ]; then
    export LD_LIBRARY_PATH="$WINE_LIB_DIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  fi
else
  export WINE_BIN="$(command -v wine 2>/dev/null || echo wine)"
  export WINESERVER_BIN="${PATCHED_WINESERVER:-$(command -v wineserver 2>/dev/null || echo wineserver)}"
fi

win() { printf 'Z:%s' "${1//\//\\}"; }

patched() {
  git -C "$1" diff "${2:---full-index}" --ignore-submodules=dirty HEAD
  git -C "$1" submodule -q foreach --recursive "git diff ${2:---full-index} --ignore-submodules=dirty HEAD"
}

submodule_of() {
  local name=${2##*/}
  name=${name#*.}
  git -C "$1" submodule -q foreach --recursive 'echo "$displaypath"' | awk -F/ -v name="${name%.patch}" '$NF == name && !found { print; found = 1 }'
}
