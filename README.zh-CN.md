# LARP-AMD Linux

本仓库是基于 Linux 优先的 VIctory-xmem 移植的 LARP-AMD 实验性版本。当前项目说明和使用步骤请参阅[英文 README](README.md)。

简要步骤：在 NixOS 上使用 `nix-shell -I nixpkgs=channel:nixos-unstable`，将
`run.conf.larp.example` 复制为本地未跟踪的 `run.conf`，设置自己的游戏目录，然后运行
`./setup.sh`、`./run.sh shaders` 和 `./run.sh play`。

本仓库只包含源代码，不含游戏文件、存档、SDK 二进制文件或驱动 DLL。项目采用
GPL-3.0-or-later，来源与改动说明见 [UPSTREAMS.md](UPSTREAMS.md)。
