# Target configurations

The following configurations are targeted for **each of Minecraft 1.21 and 1.21.11**:

- **Standard / Vanilla** — client release listed in the [Mojang version descriptors](versions.md).
- **Standard / Fabric** — combinations declared by [Fabric Meta](references.md#standard-launcher).
- **Standard / Forge** — distributions identified in the [Forge catalog](references.md#standard-launcher).
- **Lunar** — module without Fabric, offered according to the [user's launcher report](references.md#lunar).
- **Lunar + Fabric** — Fabric module offered according to the [same report](references.md#lunar).

For **Minecraft 1.7.10, 1.8 and 1.8.9**:

- **Standard / Vanilla** and **Standard / Forge** for each of the three versions.
- **Lunar** (module without Fabric) for 1.8.9 only.

This represents seventeen target configurations. Fabric is not targeted before 1.21 (Legacy Fabric is out of the generator's scope). Lunar/Forge is not included: the user's report lists no Forge module for these versions. The Lunar module without Fabric is not treated as the standard Vanilla binary.

This list describes the intended coverage, not its implementation status. Tickets and issues track table creation and validation. The [references](references.md) describe known builds and the limitations of the evidence.
