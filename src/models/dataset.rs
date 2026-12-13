use super::validation::{class_name, member_name, require, validate_type};
use super::{
    Catalog, Class, Configuration, Field, Launcher, Loader, Method, Profile, ValidationError,
};
use crate::{ProfileId, Type};
use serde::Deserialize;
use serde::de::{DeserializeOwned, Error as _};
use std::num::NonZeroU64;

/// The current schema. Schema 1 (no version-scoped symbols) is still read.
pub const SCHEMA_VERSION: u64 = 2;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawDataset")]
pub struct Dataset {
    pub schema_version: u64,
    pub data_version: NonZeroU64,
    pub catalog: Catalog,
    pub configurations: Vec<Configuration>,
    pub profiles: Vec<Profile>,
}

#[derive(Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
struct RawDataset {
    schema_version: u64,
    data_version: NonZeroU64,
    catalog: Catalog,
    configurations: Vec<Configuration>,
    profiles: Vec<Profile>,
}

impl TryFrom<RawDataset> for Dataset {
    type Error = ValidationError;

    fn try_from(raw: RawDataset) -> Result<Self, Self::Error> {
        let dataset = Self {
            schema_version: raw.schema_version,
            data_version: raw.data_version,
            catalog: raw.catalog,
            configurations: raw.configurations,
            profiles: raw.profiles,
        };
        dataset.validate()?;
        Ok(dataset)
    }
}

object_deserialize!(RawDataset);

/// `catalog.json` of a data directory.
#[derive(Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
struct CatalogFile {
    schema_version: u64,
    data_version: NonZeroU64,
    catalog: Catalog,
}

/// `<version>/<launcher>/<loader>/mappings.json` of a data directory.
#[derive(Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
struct TablesFile {
    classes: Vec<Class>,
    fields: Vec<Field>,
    methods: Vec<Method>,
}

object_deserialize!(CatalogFile, TablesFile);

/// Strict JSON: one value, no trailing data.
fn parse<T: DeserializeOwned>(json: &str) -> Result<T, serde_json::Error> {
    let mut deserializer = serde_json::Deserializer::from_str(json);
    // TypeSeed bounds recursive types; the default JSON limit cannot fit 255 arrays.
    deserializer.disable_recursion_limit();
    let value = T::deserialize(&mut deserializer)?;
    deserializer.end()?;
    Ok(value)
}

impl Dataset {
    /// Parse strict JSON and validate local constraints, without auditing references.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        parse(json)
    }

    /// Parse a data directory (`catalog.json` and one `mappings.json` per configuration,
    /// given with its Minecraft version, launcher and loader) and validate local constraints,
    /// without auditing references. Each configuration gets its own profile,
    /// `mc<version>.<launcher>.<loader>`.
    pub fn from_parts<'a>(
        catalog: &str,
        tables: impl IntoIterator<Item = (&'a str, &'a str, &'a str, &'a str)>,
    ) -> Result<Self, serde_json::Error> {
        let header: CatalogFile = parse(catalog)?;
        let mut configurations = Vec::new();
        let mut profiles = Vec::new();
        for (version, launcher, loader, json) in tables {
            let at = |e: &dyn std::fmt::Display| {
                serde_json::Error::custom(format!("{version}/{launcher}/{loader}: {e}"))
            };
            let tables: TablesFile = parse(json).map_err(|e| at(&e))?;
            let profile_id: ProfileId =
                format!("mc{}.{launcher}.{loader}", version.replace(['.', '-'], "_"))
                    .parse()
                    .map_err(|e| at(&e))?;
            configurations.push(Configuration {
                minecraft_version: version.to_owned(),
                launcher: Launcher::try_from(launcher.to_owned()).map_err(|e| at(&e))?,
                loader: Loader::try_from(loader.to_owned()).map_err(|e| at(&e))?,
                profile_id: profile_id.clone(),
            });
            profiles.push(Profile {
                profile_id,
                classes: tables.classes,
                fields: tables.fields,
                methods: tables.methods,
            });
        }
        let dataset = Self {
            schema_version: header.schema_version,
            data_version: header.data_version,
            catalog: header.catalog,
            configurations,
            profiles,
        };
        dataset.validate().map_err(serde_json::Error::custom)?;
        Ok(dataset)
    }

    /// Recheck local constraints after constructing or modifying data in Rust.
    /// Does not check cross-table references, uniqueness or catalog coverage.
    pub fn validate(&self) -> Result<(), ValidationError> {
        require(
            matches!(self.schema_version, 1 | SCHEMA_VERSION),
            "unsupported schema_version",
        )?;
        require(
            self.schema_version > 1 || self.catalog.scoped.is_empty(),
            "version-scoped symbols need schema_version 2",
        )?;
        let in_scope = |version: &String| {
            require(
                matches!(
                    version.as_str(),
                    "1.7.10" | "1.8" | "1.8.9" | "1.21" | "1.21.11"
                ),
                "stored minecraft_version must be canonical and within the approved scope",
            )
        };
        for scope in &self.catalog.scoped {
            require(
                !scope.minecraft_versions.is_empty(),
                "a version scope must list at least one Minecraft version",
            )?;
            scope.minecraft_versions.iter().try_for_each(in_scope)?;
        }
        for configuration in &self.configurations {
            in_scope(&configuration.minecraft_version)?;
            require(
                !(configuration.launcher == Launcher::Lunar
                    && configuration.loader == Loader::Forge),
                "Lunar/Forge is outside the approved configurations",
            )?;
        }
        for profile in &self.profiles {
            for class in &profile.classes {
                class_name(&class.runtime_name)?;
            }
            for field in &profile.fields {
                member_name(&field.runtime_name, false)?;
                validate_type(&field.field_type, false, 0)?;
            }
            for method in &profile.methods {
                member_name(&method.runtime_name, true)?;
                for parameter in &method.parameters {
                    validate_type(parameter, false, 0)?;
                }
                validate_type(&method.returns, true, 0)?;
                match method.runtime_name.as_str() {
                    "<init>" => require(
                        !method.is_static && method.returns == Type::Void,
                        "constructor must be non-static and return void",
                    )?,
                    "<clinit>" => require(
                        method.is_static
                            && method.parameters.is_empty()
                            && method.returns == Type::Void,
                        "class initializer must be static, parameterless and return void",
                    )?,
                    _ => (),
                }
            }
        }
        Ok(())
    }
}
