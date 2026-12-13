//! The bundled Minecraft v1 tables: every target configuration, every required symbol.
//! Expected runtime names were cross-checked against the upstream files (Mojang
//! `client_mappings`, Fabric Intermediary, MCP) and the runtime-namespace proofs of the generator.

use mc_mappings::{ClassId, Dataset, FieldId, Launcher, Loader, MethodId, ResolveError};

fn dataset() -> Dataset {
    Dataset::minecraft_v1().unwrap()
}

fn class(d: &Dataset, v: &str, l: Launcher, o: Loader, id: &str) -> String {
    let s = d.select(v, l, o).unwrap();
    s.class(&id.parse::<ClassId>().unwrap())
        .unwrap()
        .runtime_name
        .to_owned()
}

fn method(d: &Dataset, v: &str, l: Launcher, o: Loader, id: &str) -> (String, bool) {
    let s = d.select(v, l, o).unwrap();
    let m = s.method(&id.parse::<MethodId>().unwrap()).unwrap();
    (
        format!("{}.{}{}", m.owner, m.runtime_name, m.descriptor),
        m.is_static,
    )
}

fn field(d: &Dataset, v: &str, l: Launcher, o: Loader, id: &str) -> String {
    let s = d.select(v, l, o).unwrap();
    let f = s.field(&id.parse::<FieldId>().unwrap()).unwrap();
    format!("{}.{}:{}", f.owner, f.runtime_name, f.descriptor)
}

const TARGETS: [(&str, Launcher, Loader); 10] = [
    ("1.21", Launcher::Standard, Loader::None),
    ("1.21", Launcher::Standard, Loader::Fabric),
    ("1.21", Launcher::Standard, Loader::Forge),
    ("1.21", Launcher::Lunar, Loader::None),
    ("1.21", Launcher::Lunar, Loader::Fabric),
    ("1.21.11", Launcher::Standard, Loader::None),
    ("1.21.11", Launcher::Standard, Loader::Fabric),
    ("1.21.11", Launcher::Standard, Loader::Forge),
    ("1.21.11", Launcher::Lunar, Loader::None),
    ("1.21.11", Launcher::Lunar, Loader::Fabric),
];

/// Versions without Mojang mappings: catalog symbols are matched by MCP name.
const LEGACY: [(&str, Launcher, Loader); 7] = [
    ("1.7.10", Launcher::Standard, Loader::None),
    ("1.7.10", Launcher::Standard, Loader::Forge),
    ("1.8", Launcher::Standard, Loader::None),
    ("1.8", Launcher::Standard, Loader::Forge),
    ("1.8.9", Launcher::Standard, Loader::None),
    ("1.8.9", Launcher::Standard, Loader::Forge),
    ("1.8.9", Launcher::Lunar, Loader::None),
];

fn all_targets() -> impl Iterator<Item = (&'static str, Launcher, Loader)> {
    TARGETS.into_iter().chain(LEGACY)
}

#[test]
fn audit_passes_on_every_target_configuration() {
    let d = dataset();
    let report = d.audit();
    assert!(report.is_ok(), "{:#?}", report.problems);
    assert_eq!(report.configurations.len(), 17);
    for (v, l, o) in all_targets() {
        let c = report
            .configurations
            .iter()
            .find(|c| {
                c.minecraft_version == v && c.launcher == l.as_str() && c.loader == o.as_str()
            })
            .unwrap_or_else(|| panic!("{v} {l:?} {o:?} missing"));
        assert!(c.complete);
        // Symbols exist in some versions only (spec/catalog.md).
        let expected = match v {
            "1.7.10" => [53, 98, 78],
            "1.8" => [59, 97, 105],
            "1.8.9" => [59, 97, 106],
            "1.21" => [77, 90, 175],
            _ => [79, 90, 177],
        };
        assert_eq!([c.classes, c.fields, c.methods], expected);
    }
    assert_eq!(report.required, [87, 121, 205]);
}

#[test]
fn version_dependent_symbols() {
    let d = dataset();
    // Same symbol, version-specific type.
    let fall = "minecraft.entity.fall_distance";
    assert!(field(&d, "1.21", Launcher::Lunar, Loader::None, fall).ends_with(".fallDistance:F"));
    assert!(field(&d, "1.21.11", Launcher::Lunar, Loader::None, fall).ends_with(".fallDistance:D"));
    let fov = "minecraft.game_renderer.get_fov";
    let (older, _) = method(&d, "1.21", Launcher::Lunar, Loader::None, fov);
    let (newer, _) = method(&d, "1.21.11", Launcher::Lunar, Loader::None, fov);
    assert!(
        older.ends_with("FZ)D") && newer.ends_with("FZ)F"),
        "{older} {newer}"
    );
    // MCP fields where Mojang names have accessors, with a version-specific type.
    let pos = "minecraft.entity.pos_x";
    assert!(field(&d, "1.8.9", Launcher::Lunar, Loader::None, pos).ends_with(".posX:D"));
    let side = "minecraft.hit_result.side_hit";
    assert!(field(&d, "1.7.10", Launcher::Standard, Loader::Forge, side).ends_with(":I"));
    // Symbols that exist in some versions only: every such symbol resolves on the
    // configurations of its versions and is reported absent on the others.
    let (mut old, mut new) = (0, 0);
    for scope in &d.catalog.scoped {
        let id = scope.id.as_str();
        match scope.minecraft_versions.as_slice() {
            [v] if v == "1.21" => old += 1,
            [v] if v == "1.21.11" => new += 1,
            _ => {}
        }
        for (v, l, o) in all_targets() {
            let s = d.select(v, l, o).unwrap();
            let result = if let Some(c) = d.catalog.classes.iter().find(|c| c.as_str() == id) {
                s.class(c).map(drop)
            } else if let Some(f) = d.catalog.fields.iter().find(|f| f.as_str() == id) {
                s.field(f).map(drop)
            } else {
                s.method(&id.parse().unwrap()).map(drop)
            };
            if scope.minecraft_versions.iter().any(|x| x == v) {
                assert_eq!(result, Ok(()), "{id} in {v} {l:?} {o:?}");
            } else {
                assert!(
                    matches!(result, Err(ResolveError::AbsentInVersion { .. })),
                    "{id} in {v} {l:?} {o:?}: {result:?}"
                );
            }
        }
    }
    assert_eq!((old, new), (8, 12), "8 methods; 2 classes and 10 methods");
    // Most symbols exist in 1.21 and 1.21.11 only; MCP fields and helpers in 1.7.10 to 1.8.9 only.
    assert_eq!(d.catalog.scoped.len(), 240);
}

#[test]
fn catalog_page_lists_every_symbol() {
    let doc = include_str!("../spec/catalog.md");
    let d = dataset();
    let row = |class: &str| {
        doc.lines()
            .find(|l| l.starts_with(&format!("| `{class}`")))
            .unwrap_or_else(|| panic!("spec/catalog.md has no row for {class}"))
    };
    for class in &d.catalog.classes {
        row(class.as_str());
    }
    let fields = d.catalog.fields.iter().map(|i| i.as_str());
    for id in fields.chain(d.catalog.methods.iter().map(|i| i.as_str())) {
        let (class, name) = id.rsplit_once('.').unwrap();
        assert!(
            row(class).contains(&format!("`{name}`")),
            "{id} is missing from spec/catalog.md"
        );
    }
}

#[test]
fn classic_launcher_profiles() {
    let d = dataset();
    let get = "minecraft.client.get_instance";
    // Vanilla runs on obfuscated names (Mojang client_mappings: Minecraft -> fgo / gfj).
    assert_eq!(
        method(&d, "1.21", Launcher::Standard, Loader::None, get),
        ("fgo.Q()Lfgo;".into(), true)
    );
    assert_eq!(
        method(&d, "1.21.11", Launcher::Standard, Loader::None, get),
        ("gfj.V()Lgfj;".into(), true)
    );
    assert!(
        field(
            &d,
            "1.21.11",
            Launcher::Standard,
            Loader::None,
            "minecraft.client.player"
        )
        .starts_with("gfj.s:L")
    );
    // Fabric runs on Intermediary names.
    for v in ["1.21", "1.21.11"] {
        assert_eq!(
            method(&d, v, Launcher::Standard, Loader::Fabric, get),
            (
                "net/minecraft/class_310.method_1551()Lnet/minecraft/class_310;".into(),
                true
            )
        );
        assert_eq!(
            field(
                &d,
                v,
                Launcher::Standard,
                Loader::Fabric,
                "minecraft.client.player"
            ),
            "net/minecraft/class_310.field_1724:Lnet/minecraft/class_746;"
        );
        // Forge (>= 1.20.6) runs on Mojang names.
        assert_eq!(
            method(&d, v, Launcher::Standard, Loader::Forge, get),
            (
                "net/minecraft/client/Minecraft.getInstance()Lnet/minecraft/client/Minecraft;"
                    .into(),
                true
            )
        );
    }
}

#[test]
fn lunar_profiles_are_detected_not_assumed() {
    let d = dataset();
    for v in ["1.21", "1.21.11"] {
        // Lunar without loader: Mojang names, unlike standard Vanilla.
        assert_eq!(
            class(&d, v, Launcher::Lunar, Loader::None, "minecraft.client"),
            "net/minecraft/client/Minecraft"
        );
        assert_ne!(
            class(&d, v, Launcher::Lunar, Loader::None, "minecraft.client"),
            class(&d, v, Launcher::Standard, Loader::None, "minecraft.client")
        );
        // Lunar + Fabric: Intermediary names, same table as standard Fabric.
        assert_eq!(
            method(
                &d,
                v,
                Launcher::Lunar,
                Loader::Fabric,
                "minecraft.living_entity.get_health"
            ),
            method(
                &d,
                v,
                Launcher::Standard,
                Loader::Fabric,
                "minecraft.living_entity.get_health"
            )
        );
        let lunar = d.select(v, Launcher::Lunar, Loader::Fabric).unwrap();
        let standard = d.select(v, Launcher::Standard, Loader::Fabric).unwrap();
        assert_eq!(
            (
                &lunar.profile.classes,
                &lunar.profile.fields,
                &lunar.profile.methods
            ),
            (
                &standard.profile.classes,
                &standard.profile.fields,
                &standard.profile.methods
            ),
            "identical after verification"
        );
        assert_ne!(
            lunar.configuration, standard.configuration,
            "identities stay separate"
        );
    }
    assert!(matches!(
        d.select("1.21.11", Launcher::Lunar, Loader::Forge),
        Err(ResolveError::UnsupportedConfiguration { .. })
    ));
}

#[test]
fn renamed_symbols_keep_their_identity() {
    let d = dataset();
    let id = "minecraft.resource_location";
    assert_eq!(
        class(&d, "1.21", Launcher::Lunar, Loader::None, id),
        "net/minecraft/resources/ResourceLocation"
    );
    assert_eq!(
        class(&d, "1.21.11", Launcher::Lunar, Loader::None, id),
        "net/minecraft/resources/Identifier"
    );
    assert_eq!(
        class(&d, "1.21.11", Launcher::Standard, Loader::Fabric, id),
        "net/minecraft/class_2960"
    );
    assert_eq!(
        method(
            &d,
            "1.21.11",
            Launcher::Standard,
            Loader::Forge,
            "minecraft.resource_key.location"
        ),
        (
            "net/minecraft/resources/ResourceKey.identifier()Lnet/minecraft/resources/Identifier;"
                .into(),
            false
        )
    );
}

#[test]
fn members_resolve_to_their_declaring_class() {
    let d = dataset();
    let (execute, _) = method(
        &d,
        "1.21.11",
        Launcher::Lunar,
        Loader::None,
        "minecraft.blockable_event_loop.execute",
    );
    assert_eq!(
        execute,
        "net/minecraft/util/thread/BlockableEventLoop.execute(Ljava/lang/Runnable;)V"
    );
    let (click, is_static) = method(
        &d,
        "1.21",
        Launcher::Standard,
        Loader::Forge,
        "minecraft.multi_player_game_mode.handle_inventory_mouse_click",
    );
    assert_eq!(
        click,
        "net/minecraft/client/multiplayer/MultiPlayerGameMode.handleInventoryMouseClick(IIILnet/minecraft/world/inventory/ClickType;Lnet/minecraft/world/entity/player/Player;)V"
    );
    assert!(!is_static);
}

#[test]
fn only_the_target_versions_are_supported() {
    let d = dataset();
    assert_eq!(
        d.select("1.21.0", Launcher::Standard, Loader::None)
            .unwrap()
            .profile
            .profile_id,
        d.select("1.21", Launcher::Standard, Loader::None)
            .unwrap()
            .profile
            .profile_id
    );
    for v in ["1.7.10", "1.8", "1.8.9"] {
        assert!(d.select(v, Launcher::Standard, Loader::None).is_ok(), "{v}");
    }
    for v in [
        "1.21.1",
        "1.21.10",
        "26.1",
        "1.21.11-rc1",
        "1.8.0",
        "1.8.8",
        "1.7.2",
    ] {
        assert!(
            d.select(v, Launcher::Standard, Loader::None).is_err(),
            "{v}"
        );
    }
}

#[test]
fn symbols_for_the_mc_bridge_write_operations() {
    let d = dataset();
    for (v, l, o) in TARGETS {
        // set_velocity uses the (double, double, double) overload: no Vec3 construction.
        let (m, is_static) = method(&d, v, l, o, "minecraft.entity.set_delta_movement");
        assert!(m.ends_with("(DDD)V") && !is_static, "{v} {l:?} {o:?}: {m}");
        // click_slot passes ClickType enum constants, read as static fields.
        let s = d.select(v, l, o).unwrap();
        let click_type = class(&d, v, l, o, "minecraft.click_type");
        for id in ["pickup", "quick_move", "swap", "throw"] {
            let f = s
                .field(
                    &format!("minecraft.click_type.{id}")
                        .parse::<FieldId>()
                        .unwrap(),
                )
                .unwrap();
            assert!(f.is_static);
            assert_eq!(
                (f.owner, f.descriptor.as_str()),
                (click_type.as_str(), format!("L{click_type};").as_str())
            );
        }
    }
    assert_eq!(
        field(
            &d,
            "1.21.11",
            Launcher::Lunar,
            Loader::None,
            "minecraft.click_type.quick_move"
        ),
        "net/minecraft/world/inventory/ClickType.QUICK_MOVE:Lnet/minecraft/world/inventory/ClickType;"
    );
}

#[test]
fn legacy_profiles() {
    let d = dataset();
    let get = "minecraft.client.get_instance";
    // Vanilla runs on obfuscated names, Forge on SRG names, Lunar 1.8.9 on MCP names.
    assert_eq!(
        method(&d, "1.7.10", Launcher::Standard, Loader::None, get),
        ("bao.B()Lbao;".into(), true)
    );
    assert_eq!(
        method(&d, "1.8", Launcher::Standard, Loader::None, get),
        ("bsu.z()Lbsu;".into(), true)
    );
    assert_eq!(
        method(&d, "1.8.9", Launcher::Standard, Loader::None, get),
        ("ave.A()Lave;".into(), true)
    );
    for v in ["1.7.10", "1.8", "1.8.9"] {
        assert_eq!(
            method(&d, v, Launcher::Standard, Loader::Forge, get),
            (
                "net/minecraft/client/Minecraft.func_71410_x()Lnet/minecraft/client/Minecraft;"
                    .into(),
                true
            )
        );
    }
    assert_eq!(
        method(&d, "1.8.9", Launcher::Lunar, Loader::None, get),
        (
            "net/minecraft/client/Minecraft.getMinecraft()Lnet/minecraft/client/Minecraft;".into(),
            true
        )
    );
    // In 1.7.10 the network client player is EntityPlayerSP's subclass.
    assert_eq!(
        class(
            &d,
            "1.7.10",
            Launcher::Standard,
            Loader::Forge,
            "minecraft.local_player"
        ),
        "net/minecraft/client/entity/EntityClientPlayerMP"
    );
    // Same symbol, legacy type: a keyboard code instead of InputConstants.Key.
    assert!(
        field(
            &d,
            "1.8.9",
            Launcher::Lunar,
            Loader::None,
            "minecraft.key_mapping.key"
        )
        .ends_with(".keyCode:I")
    );
    // Symbols without a legacy equivalent are absent, not guessed.
    for (v, l, o) in LEGACY {
        let s = d.select(v, l, o).unwrap();
        assert!(matches!(
            s.class(&"minecraft.click_type".parse::<ClassId>().unwrap()),
            Err(ResolveError::AbsentInVersion { .. })
        ));
    }
}

#[test]
fn every_data_directory_is_bundled() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut on_disk = Vec::new();
    for v in std::fs::read_dir(&data)
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
    {
        for l in std::fs::read_dir(v.path()).unwrap().flatten() {
            for o in std::fs::read_dir(l.path()).unwrap().flatten() {
                assert!(o.path().join("mappings.json").is_file(), "{:?}", o.path());
                assert!(o.path().join("provenance.json").is_file(), "{:?}", o.path());
                on_disk.push(format!(
                    "{}/{}/{}",
                    v.file_name().to_string_lossy(),
                    l.file_name().to_string_lossy(),
                    o.file_name().to_string_lossy()
                ));
            }
        }
    }
    let mut bundled: Vec<String> = mc_mappings::TABLES
        .iter()
        .map(|(v, l, o, _)| format!("{v}/{l}/{o}"))
        .collect();
    on_disk.sort();
    bundled.sort();
    assert_eq!(on_disk, bundled);
}
