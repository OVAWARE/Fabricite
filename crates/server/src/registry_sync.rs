use std::collections::HashSet;

use calcite_protocol::EncodeError;
use calcite_protocol::configuration::{self, KnownPack};
use calcite_registries::{LoadedRegistry, pack_registries};

use crate::config::Configuration;

pub struct RegistrySync {
    pub start: Vec<Vec<u8>>,
    pub known_packs: Vec<KnownPack>,
    pub registries: Vec<Vec<u8>>,
    pub unknown_client: Vec<Vec<u8>>,
    /// Fabric API's registry sync, when mods added entries to the registries a Fabric client numbers itself.
    pub fabric: Option<Vec<u8>>,
}

impl RegistrySync {
    pub fn build(settings: &Configuration, bug_report_link: Option<&str>, world: &[LoadedRegistry], offered: &[calcite_registries::KnownPack]) -> Result<RegistrySync, EncodeError> {
        let known_packs: Vec<KnownPack> = offered
            .iter()
            .map(|pack| KnownPack { namespace: pack.namespace.clone(), id: pack.id.clone(), version: pack.version.clone() })
            .collect();
        let features: Vec<&str> = settings.enabled_features.iter().map(String::as_str).collect();
        let mut start = vec![configuration::brand(&settings.client_brand)?];
        if let Some(link) = bug_report_link {
            start.push(configuration::bug_report_link(link)?);
        }
        start.push(configuration::update_enabled_features(&features)?);
        start.push(configuration::select_known_packs(&known_packs)?);
        let negotiated: HashSet<calcite_registries::KnownPack> = offered.iter().cloned().collect();
        let registries = encoded(world, &negotiated)?;
        let unknown_client = encoded(world, &HashSet::new())?;
        Ok(RegistrySync { start, known_packs, registries, unknown_client, fabric: fabric_registry_sync()? })
    }
}

/// The built-in registries Fabric API marks `SYNCED` (`FabricRegistryInit`): a modded Fabric client renumbers these
/// to the server's ids when the server sends them.
const FABRIC_SYNCED: &[&str] = &[
    "minecraft:sound_event",
    "minecraft:fluid",
    "minecraft:mob_effect",
    "minecraft:block",
    "minecraft:entity_type",
    "minecraft:item",
    "minecraft:potion",
    "minecraft:particle_type",
    "minecraft:block_entity_type",
    "minecraft:custom_stat",
    "minecraft:command_argument_type",
    "minecraft:menu",
    "minecraft:attribute",
    "minecraft:stat_type",
    "minecraft:villager_type",
    "minecraft:villager_profession",
    "minecraft:game_event",
    "minecraft:number_format_type",
    "minecraft:position_source_type",
    "minecraft:data_component_type",
    "minecraft:data_component_predicate_type",
    "minecraft:map_decoration_type",
    "minecraft:consume_effect_type",
    "minecraft:recipe_display",
    "minecraft:slot_display",
    "minecraft:recipe_book_category",
    "minecraft:point_of_interest_type",
    "minecraft:debug_subscription",
];

/// Fabric API's `fabric:registry/sync` packet, as its server sends it: every synced registry holding an entry of a
/// mod's namespace, with the server's raw ids. Nothing when no mod added to them (a vanilla build).
fn fabric_registry_sync() -> Result<Option<Vec<u8>>, EncodeError> {
    let modded: Vec<(&str, &[&str])> = FABRIC_SYNCED
        .iter()
        .filter_map(|name| calcite_data::registry(name))
        .filter(|registry| registry.entries.iter().any(|entry| !entry.starts_with("minecraft:")))
        .map(|registry| (registry.name, registry.entries))
        .collect();
    if modded.is_empty() {
        return Ok(None);
    }
    configuration::fabric_registry_sync(&modded).map(Some)
}

fn encoded(world: &[LoadedRegistry], known: &HashSet<calcite_registries::KnownPack>) -> Result<Vec<Vec<u8>>, EncodeError> {
    pack_registries(world, known).iter().map(|registry| configuration::registry_data(registry.name, &registry.entries)).collect()
}
