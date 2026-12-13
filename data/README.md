# Generated tables

This directory is a dataset in the [table format](../spec/table-format.md#data-directory)
(`schema_version` 2, `data_version` 6) for the seventeen [target configurations](../spec/configurations.md),
one directory per configuration:

```
data/
  catalog.json                    symbols of the Minecraft v1 catalog, shared by every configuration
  1.7.10/standard/{none,forge}/
  1.8/standard/{none,forge}/
  1.8.9/standard/{none,forge}/
  1.8.9/lunar/none/
  1.21/standard/{none,fabric,forge}/
  1.21/lunar/{none,fabric}/
  1.21.11/standard/{none,fabric,forge}/
  1.21.11/lunar/{none,fabric}/
```

Each configuration directory holds `mappings.json` (the runtime names and signatures of that
configuration) and `provenance.json` (where they come from). `none` is the configuration without a
loader: Vanilla for the standard launcher, the Lunar module for Lunar.

It is produced by `mc_mappings_generator` (repository `mc_mappings_generator`,
`consumers/mc_mappings/build-dataset.sh OUT 6`, output `OUT/data`) from the Minecraft v1 catalog
(`consumers/mc_mappings/catalog-v1.json` there), listed in [spec/catalog.md](../spec/catalog.md).
Load it with `Dataset::minecraft_v1()`; check it with `cargo run --example audit` (or
`cargo run --example audit -- path/to/data` for a generated directory). A new configuration
directory must also be added to the `bundled!` list in `src/lib.rs`; a test fails otherwise.
Every catalog symbol is resolved and verified in every configuration of the Minecraft versions it
exists in. Some configurations have identical tables (for 1.21 and 1.21.11, Lunar + Fabric and
standard Fabric; Lunar without loader and standard Forge); each still has its own file.

The 1.7.10, 1.8 and 1.8.9 tables were converted from the generator files pinned by
`mappings.lock.json` (MCP `mcp_stable` 12-1.7.10, 18-1.8, 22-1.8.9; Forge 1.7.10-10.13.4.1614,
1.8-11.14.4.1563, 1.8.9-11.15.1.2318; Lunar 1.8.9 class cache). The tables of `data_version` 6 are
those of `data_version` 5, split per configuration.

Each `provenance.json` records the generated file's SHA-256 and its upstream inputs (URLs,
SHA-256, licences, loader builds, Lunar class-cache hashes) and the proof of the runtime namespace.
Observed runtime namespaces: standard Vanilla `official` (obfuscated), standard and Lunar Fabric
`intermediary`, standard Forge and Lunar without loader `mojang` (1.21, 1.21.11); standard Forge
`srg` and Lunar 1.8.9 `mcp` (1.7.10 to 1.8.9).

Runtime names come from Mojang mappings, Intermediary (CC0), MCP mappings and the Lunar class cache; they are
distributed as-is under the notice in the [README](../README.md#licence).
