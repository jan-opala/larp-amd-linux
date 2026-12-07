{ pkgs ? import <nixpkgs> { config.allowUnfree = true; } }:

let
  mingw = pkgs.pkgsCross.mingwW64;
  llvm = pkgs.llvmPackages;

  clangCl = pkgs.writeShellScriptBin "clang-cl" ''
    exec -a clang-cl ${llvm.clang-unwrapped}/bin/clang-cl \
      /clang:-resource-dir=${llvm.clang}/resource-root "$@"
  '';
in
(pkgs.buildFHSEnv {
  name = "victory-shell";

  targetPkgs = p: with p; [
    bashInteractive git curl unzip gnutar gzip xz
    which file procps util-linux systemd
    rustup python3 pkg-config ninja glslang
    gnumake flex bison gcc binutils

    clangCl llvm.lld llvm.llvm
    mingw.stdenv.cc mingw.stdenv.cc.bintools
    mingw.windows.mcfgthreads mingw.windows.pthreads

    libdrm wayland wayland-protocols wayland-scanner
    libx11 libxcb libxrandr libxshmfence libxext
    libxfixes libxrender libxxf86vm libxau
    libxdmcp xorgproto
    zlib zstd expat elfutils udev libdisplay-info

    wineWow64Packages.unstable
    vulkan-loader vulkan-tools libpulseaudio pipewire

    lsfg-vk
    lsfg-vk-ui
  ];

  extraOutputsToInstall = [ "dev" ];

  profile = ''
    export USE_SYSTEM_WINE=1
    export PKG_CONFIG_PATH=/usr/lib/pkgconfig:/usr/share/pkgconfig

    export NIX_LDFLAGS_x86_64_w64_mingw32="-L${pkgs.lib.getLib mingw.windows.mcfgthreads}/lib -L${pkgs.lib.getLib mingw.windows.pthreads}/lib"

    export NIX_CFLAGS_COMPILE_x86_64_w64_mingw32="-isystem ${pkgs.lib.getDev mingw.windows.mcfgthreads}/include -isystem ${pkgs.lib.getDev mingw.windows.pthreads}/include"

    export WINEDLLPATH="${pkgs.lib.getBin mingw.windows.mcfgthreads}/bin:${pkgs.lib.getBin mingw.windows.pthreads}/bin''${WINEDLLPATH:+:$WINEDLLPATH}"
  '';

  runScript = "bash";
}).env
