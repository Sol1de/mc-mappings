# Target Minecraft versions

The intended coverage includes **1.21 and 1.21.11**, and **1.7.10, 1.8 and 1.8.9**, for the [listed configurations](configurations.md).

| Version | Java version in the official profile | Mojang version descriptor |
| --- | --- | --- |
| 1.21 | 21 | [Metadata](https://piston-meta.mojang.com/v1/packages/f7840475dae7c9ca4968b8198055db8d708a162d/1.21.json) |
| 1.21.11 | 21 | [Metadata](https://piston-meta.mojang.com/v1/packages/35f8a9bc4874e2c95e51b3ad21e043a33776f7c2/1.21.11.json) |
| 1.7.10 | 8 | [Metadata](https://piston-meta.mojang.com/v1/packages/ed5d8789ed29872ea2ef1c348302b0c55e3f3468/1.7.10.json) |
| 1.8 | 8 | Mojang manifest, entry `1.8` |
| 1.8.9 | 8 | Mojang manifest, entry `1.8.9` |

1.7.10, 1.8 and 1.8.9 have no Mojang mappings: catalog symbols are matched by their MCP names
(`mcp_stable` 12-1.7.10, 18-1.8, 22-1.8.9). Standard Vanilla and Forge run on Java 8 there; Lunar
runs its own JVM.

The descriptors come from the [official Mojang manifest](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json). Each contains a client and a client_mappings reference; their download details and hashes are retained in the [evidence](references.md).

Versions are exact identities: 1.21 does not refer to the entire 1.21.x series. The existence of Mojang mappings does not guarantee that Fabric, Forge, or Lunar use the same names at runtime. Rules for adding versions and preserving support are in the [README](README.md#coverage-changes-and-regression-checks).

The only input alias is `1.21.0`, normalized to `1.21`. After this normalization, a version must occur in the mapping registry for the requested configuration to be supported. Other inputs, including unlisted stable versions, snapshots, pre-releases, and release candidates, are all unsupported without separate version categories. See the [selection rules](model.md#configuration-selection).
