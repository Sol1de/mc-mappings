# Generated tables

`minecraft-v1.json` is a dataset in the [table format](../spec/table-format.md)
(`schema_version` 2, `data_version` 5) for the seventeen [target configurations](../spec/configurations.md):
Minecraft 1.21 and 1.21.11 × standard Vanilla/Fabric/Forge, Lunar and Lunar + Fabric; Minecraft
1.7.10, 1.8 and 1.8.9 × standard Vanilla/Forge; Lunar 1.8.9.

It is produced by `mc_mappings_generator` (repository `mc_mappings_generator`,
`consumers/mc_mappings/build-dataset.sh OUT 5`) from the Minecraft v1 catalog
(`consumers/mc_mappings/catalog-v1.json` there), listed in [spec/catalog.md](../spec/catalog.md).
Load it with `Dataset::minecraft_v1()`; check it with `cargo run --example audit`.
Every catalog symbol is resolved and verified in every configuration of the Minecraft versions it
exists in; identical tables are shared (13 profiles for 17 configurations: for 1.21 and 1.21.11,
one for standard Vanilla, one for both Fabric configurations, one for Forge and Lunar without
loader; for 1.7.10, 1.8 and 1.8.9, one per configuration).

The 1.7.10, 1.8 and 1.8.9 profiles were converted from the generator files pinned by
`mappings.lock.json` (MCP `mcp_stable` 12-1.7.10, 18-1.8, 22-1.8.9; Forge 1.7.10-10.13.4.1614,
1.8-11.14.4.1563, 1.8.9-11.15.1.2318; Lunar 1.8.9 class cache). The 1.21 and 1.21.11 profiles are
those of `data_version` 3, unchanged: the catalog changes did not touch their symbols.

`minecraft-v1.provenance.json` records, per configuration, the generated file's SHA-256 and its
upstream inputs (URLs, SHA-256, licences, loader builds, Lunar class-cache hashes) and the proof of
the runtime namespace. Observed runtime namespaces: standard Vanilla `official` (obfuscated),
standard and Lunar Fabric `intermediary`, standard Forge and Lunar without loader `mojang` (1.21,
1.21.11); standard Forge `srg` and Lunar 1.8.9 `mcp` (1.7.10 to 1.8.9).

Runtime names come from Mojang mappings, Intermediary (CC0), MCP mappings and the Lunar class cache; they are
distributed as-is under the notice in the [README](../README.md#licence).
