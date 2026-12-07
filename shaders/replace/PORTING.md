# LARP-AMD shader replacements

The HLSL replacements and their `.views`, `.interface`, and README source
come from [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd),
source snapshot `1c2a608` (GPL-3.0-or-later). They are compiled as DXIL by
`apps/victory/build.rs` and selected by the BLAKE3 hash of the game's shader
container.

These sources are staged, not yet integrated into rendering. The 21
non-ray-tracing shaders compile, but currently fail xmem's interface check:
they require LARP's `t252` descriptor-table lists (and some also require its
`t253` raw-view shifts). The 64 ray-query shaders are not compiled or applied;
they additionally require LARP's structure-view and geometry integration.
All failures fall back to xmem's translated shader. No LARP replacement is
currently active in the game.

No game files are included. The shader sources are attributed to their
authors and distributed under the license of the donor project.
