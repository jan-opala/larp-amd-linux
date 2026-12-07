# Upstream sources

This repository is a source snapshot that combines and adapts two GPL-licensed
projects:

- [LARP-AMD](https://github.com/iceboerg00/larp-amd), version 4.5.1, commit
  `52b27468d8b3126c0d89d449e978b2af69a61d94`. The in-tree `apps/larp`,
  `crates/larp-*`, and `shaders/replace` are derived from this source. The Linux
  launcher/build integration and subsequent local frame-generation pacing and
  reporting changes are adaptations for this project.
- [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem), including its Linux
  RADV/vkd3d-proton work, benchmark path, setup scripts, and retained runtime
  changes. This checkout also incorporates upstream xmem history through the
  merge at `2c6501e1`, followed by local changes on the integration branch.

The upstream projects and their contributors retain their respective
copyrights. This project is distributed under GPL-3.0-or-later; see
`LICENSE`. Third-party notices for specific components are in
`THIRD-PARTY.md` and in the component directories.

The `shaders/replace` directory contains source HLSL rewrites and binding
metadata. Compiled DXIL, game files, game saves, SDK binaries, and driver DLLs
are not included.
