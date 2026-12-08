# Linux setup and build

[Back to README](../README.md)

## Build environment

Use the repository's Nix shell with the unstable channel. This pins the Wine
and LSFG versions used by the local setup:

```sh
nix-shell -I nixpkgs=channel:nixos-unstable
```

Do not run setup or build commands as root. The shell provides the cross
compiler, LLVM tools, Rust, Wine, and the Linux development libraries. The
project also supports a compatible host environment with the tools listed in
`shell.nix`.

## First setup

1. Copy `run.conf.larp.example` to `run.conf` and set `GAME` to the directory
   containing `game_scarlett_master.exe`.
2. In the Nix shell, run:

   ```sh
   ./setup.sh
   ```

   The default setup prepares the Windows SDK, helper DLLs, patched Mesa,
   vkd3d-proton, Wine/wineserver or the selected Proton environment, FSR files,
   and the LARP executable. Dependencies and user data remain under ignored
   local directories.
3. Prepare game shaders and launch normally:

   ```sh
   ./run.sh shaders
   ./run.sh play
   ```

The first run can compile shaders and pipelines for several minutes. Leave it
running until the game's preparation finishes.

## Launch with Proton CachyOS

`./setup.sh` prepares the repository Wine runtime and Proton CachyOS. Set
`LARP_USE_PROTON=1` to select the CachyOS runtime and its separate
`local/prefix-proton` prefix. Both runtimes use the same saves directory
configured by `LARP_DATA_DIR` in `run.conf` (the example uses `local/data`).
To switch for one launch:

```sh
LARP_USE_PROTON=1 ./run.sh play
```

Or set `LARP_USE_PROTON=1` in `run.conf` to make Proton the default. Set it to
`0` to explicitly use Wine. When the setting is absent, the pre-existing runtime
selection behavior is retained. To prepare Proton later without running all
setup steps, use:

```sh
./setup.sh proton prefix_proton
```

The Proton download is selected from CachyOS's latest x86_64 release and
verified against its published SHA-512 checksum.

## Incremental work

```sh
./build.sh                 # rebuild the LARP Windows executable
./setup.sh larp             # setup wrapper for the same source build
./setup.sh mesa             # rebuild Mesa only when its patch or source changes
./setup.sh vkd3d            # rebuild vkd3d-proton only when needed
./setup.sh fsr4             # prepare/update the FidelityFX runtime files
```

`build.sh` targets `x86_64-pc-windows-msvc` with clang-cl, lld-link, llvm-lib,
the local Windows SDK, and `-C target-cpu=x86-64-v3`. It runs the build under a
user systemd scope with a memory cap and timeout. `PROFILE=diag ./build.sh`
builds the diagnostics profile.

## Versions and local files

`setup.sh` is the authoritative list of dependency URLs, revisions, checksums,
and patch steps. It builds or downloads into `deps/`; runtime state, saves,
shader caches, and logs live outside Git under `local/` or the user's XDG
directories. The repository intentionally does not commit those files.

If the Mesa patch changes, rebuild Mesa with `./setup.sh mesa`. Do not rebuild
unrelated Wine, Mesa, vkd3d-proton, or FidelityFX components for a source-only
change.
