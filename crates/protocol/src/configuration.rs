use calcite_data::packets::configuration::{clientbound, serverbound};
use calcite_data::TagSet;
use calcite_nbt::{Accounter, Tag};

use crate::component::Component;
use crate::cookie;
use crate::inbound::{self, PacketError, Table};
use crate::reader::{DecodeError, MAX_STRING, Reader};
use crate::writer::{EncodeError, write_utf, write_varint};

const MAX_LANGUAGE_LENGTH: usize = 16;
const MAX_DISCARDED_PAYLOAD: usize = 32767;
const MAX_KNOWN_PACKS: usize = 64;
const MAX_CLICK_PAYLOAD: usize = 65536;
const CLICK_PAYLOAD_QUOTA: u64 = 32768;
const CLICK_PAYLOAD_DEPTH: u32 = 16;
const RESOURCE_PACK_ACTIONS: i32 = 8;
const CHAT_VISIBILITIES: i32 = 3;
const PARTICLE_STATUSES: i32 = 3;
const BRAND_CHANNEL: &str = "minecraft:brand";
const MAX_PACK_HASH: usize = 40;
const BUG_REPORT_LINK: i32 = 0;

const TABLE: Table = Table {
    state: "configuration",
    packets: &serverbound::BY_ID,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInformation {
    pub language: String,
    pub view_distance: i8,
    pub chat_visibility: i32,
    pub chat_colors: bool,
    pub model_customisation: u8,
    pub main_hand: i32,
    pub text_filtering: bool,
    pub allows_listing: bool,
    pub particle_status: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownPack {
    pub namespace: String,
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Serverbound {
    ClientInformation(ClientInformation),
    CookieResponse,
    Brand(String),
    CustomPayload,
    FinishConfiguration,
    KeepAlive(i64),
    Pong,
    ResourcePack { id: u128, action: i32 },
    SelectKnownPacks(Vec<KnownPack>),
    CustomClickAction,
    AcceptCodeOfConduct,
}

impl Serverbound {
    pub fn decode(body: &[u8]) -> Result<Serverbound, PacketError> {
        inbound::decode(body, &TABLE, |id, reader| match id {
            serverbound::CLIENT_INFORMATION => Ok(Serverbound::ClientInformation(
                read_client_information(reader)?,
            )),
            serverbound::COOKIE_RESPONSE => {
                cookie::read_response(reader)?;
                Ok(Serverbound::CookieResponse)
            }
            serverbound::CUSTOM_PAYLOAD => Ok(match read_custom_payload(reader)? {
                Some(brand) => Serverbound::Brand(brand),
                None => Serverbound::CustomPayload,
            }),
            serverbound::FINISH_CONFIGURATION => Ok(Serverbound::FinishConfiguration),
            serverbound::KEEP_ALIVE => Ok(Serverbound::KeepAlive(reader.i64()?)),
            serverbound::PONG => {
                reader.i32()?;
                Ok(Serverbound::Pong)
            }
            serverbound::RESOURCE_PACK => {
                let (id, action) = read_resource_pack(reader)?;
                Ok(Serverbound::ResourcePack { id, action })
            }
            serverbound::SELECT_KNOWN_PACKS => {
                let count = reader.length(MAX_KNOWN_PACKS)?;
                let mut packs = Vec::with_capacity(count);
                for _ in 0..count {
                    packs.push(KnownPack {
                        namespace: reader.utf(MAX_STRING)?,
                        id: reader.utf(MAX_STRING)?,
                        version: reader.utf(MAX_STRING)?,
                    });
                }
                Ok(Serverbound::SelectKnownPacks(packs))
            }
            serverbound::CUSTOM_CLICK_ACTION => {
                reader.identifier()?;
                read_click_payload(reader)?;
                Ok(Serverbound::CustomClickAction)
            }
            serverbound::ACCEPT_CODE_OF_CONDUCT => Ok(Serverbound::AcceptCodeOfConduct),
            _ => Err(DecodeError::UnknownPacket(id)),
        })
    }
}

pub(crate) fn read_client_information(
    reader: &mut Reader,
) -> Result<ClientInformation, DecodeError> {
    Ok(ClientInformation {
        language: reader.utf(MAX_LANGUAGE_LENGTH)?,
        view_distance: reader.i8()?,
        chat_visibility: reader.varint()?.rem_euclid(CHAT_VISIBILITIES),
        chat_colors: reader.bool()?,
        model_customisation: reader.u8()?,
        main_hand: match reader.varint()? {
            1 => 1,
            _ => 0,
        },
        text_filtering: reader.bool()?,
        allows_listing: reader.bool()?,
        particle_status: reader.varint()?.rem_euclid(PARTICLE_STATUSES),
    })
}

pub(crate) fn read_resource_pack(reader: &mut Reader) -> Result<(u128, i32), DecodeError> {
    let id = reader.uuid()?;
    let action = reader.varint()?;
    if !(0..RESOURCE_PACK_ACTIONS).contains(&action) {
        return Err(DecodeError::BadEnum);
    }
    Ok((id, action))
}

pub(crate) fn read_custom_payload(reader: &mut Reader) -> Result<Option<String>, DecodeError> {
    if reader.identifier()? == BRAND_CHANNEL {
        return Ok(Some(reader.utf(MAX_STRING)?));
    }
    if reader.rest().len() > MAX_DISCARDED_PAYLOAD {
        return Err(DecodeError::TooLarge);
    }
    Ok(None)
}

pub(crate) fn read_click_payload(reader: &mut Reader) -> Result<(), DecodeError> {
    let size = reader.varint()?;
    if i64::from(size) > MAX_CLICK_PAYLOAD as i64 {
        return Err(DecodeError::TooLarge);
    }
    let size = usize::try_from(size).map_err(|_| DecodeError::NegativeLength)?;
    let payload = reader.bytes(size)?;
    let mut accounter = Accounter::with_max_depth(CLICK_PAYLOAD_QUOTA, CLICK_PAYLOAD_DEPTH);
    calcite_nbt::read_any(payload, &mut accounter).map_err(|_| DecodeError::BadNbt)?;
    Ok(())
}

pub fn client_information(information: &ClientInformation) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::with_capacity(32);
    write_varint(&mut out, serverbound::CLIENT_INFORMATION);
    write_utf(&mut out, &information.language, MAX_LANGUAGE_LENGTH)?;
    out.push(information.view_distance as u8);
    write_varint(&mut out, information.chat_visibility);
    out.push(u8::from(information.chat_colors));
    out.push(information.model_customisation);
    write_varint(&mut out, information.main_hand);
    out.push(u8::from(information.text_filtering));
    out.push(u8::from(information.allows_listing));
    write_varint(&mut out, information.particle_status);
    Ok(out)
}

pub fn select_known_packs_reply(packs: &[KnownPack]) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, serverbound::SELECT_KNOWN_PACKS);
    write_known_packs(&mut out, packs)?;
    Ok(out)
}

pub fn brand(brand: &str) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::with_capacity(brand.len() + 20);
    write_varint(&mut out, clientbound::CUSTOM_PAYLOAD);
    write_utf(&mut out, BRAND_CHANNEL, MAX_STRING)?;
    write_utf(&mut out, brand, MAX_STRING)?;
    Ok(out)
}

pub fn update_enabled_features(features: &[&str]) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::UPDATE_ENABLED_FEATURES);
    write_varint(&mut out, features.len() as i32);
    for feature in features {
        write_utf(&mut out, feature, MAX_STRING)?;
    }
    Ok(out)
}

pub fn select_known_packs(packs: &[KnownPack]) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::SELECT_KNOWN_PACKS);
    write_known_packs(&mut out, packs)?;
    Ok(out)
}

fn write_known_packs(out: &mut Vec<u8>, packs: &[KnownPack]) -> Result<(), EncodeError> {
    write_varint(out, packs.len() as i32);
    for pack in packs {
        write_utf(out, &pack.namespace, MAX_STRING)?;
        write_utf(out, &pack.id, MAX_STRING)?;
        write_utf(out, &pack.version, MAX_STRING)?;
    }
    Ok(())
}

pub fn registry_data(name: &str, entries: &[(String, Option<Tag>)]) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::REGISTRY_DATA);
    write_utf(&mut out, name, MAX_STRING)?;
    write_varint(&mut out, entries.len() as i32);
    for (entry, data) in entries {
        write_utf(&mut out, entry, MAX_STRING)?;
        out.push(u8::from(data.is_some()));
        if let Some(data) = data {
            calcite_nbt::write_any(Some(data), &mut out);
        }
    }
    Ok(out)
}

pub fn update_tags(tags: &TagSet) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::UPDATE_TAGS);
    let networked = tags.networked();
    write_varint(&mut out, networked.len() as i32);
    for registry in networked {
        write_utf(&mut out, registry.registry, MAX_STRING)?;
        write_varint(&mut out, registry.tags.len() as i32);
        for tag in &registry.tags {
            write_utf(&mut out, &tag.name, MAX_STRING)?;
            write_varint(&mut out, tag.entries.len() as i32);
            for &entry in &tag.entries {
                write_varint(&mut out, entry as i32);
            }
        }
    }
    Ok(out)
}

pub fn keep_alive(id: i64) -> Vec<u8> {
    let mut out = Vec::with_capacity(9);
    write_varint(&mut out, clientbound::KEEP_ALIVE);
    out.extend_from_slice(&id.to_be_bytes());
    out
}

pub fn keep_alive_reply(id: i64) -> Vec<u8> {
    let mut out = Vec::with_capacity(9);
    write_varint(&mut out, serverbound::KEEP_ALIVE);
    out.extend_from_slice(&id.to_be_bytes());
    out
}

pub fn finish_configuration() -> Vec<u8> {
    let mut out = Vec::with_capacity(1);
    write_varint(&mut out, clientbound::FINISH_CONFIGURATION);
    out
}

pub fn finish_configuration_reply() -> Vec<u8> {
    let mut out = Vec::with_capacity(1);
    write_varint(&mut out, serverbound::FINISH_CONFIGURATION);
    out
}

pub fn disconnect(reason: &Component) -> Vec<u8> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::DISCONNECT);
    calcite_nbt::write_any(Some(&reason.to_nbt()), &mut out);
    out
}

pub struct ResourcePackPush<'a> {
    pub id: u128,
    pub url: &'a str,
    pub hash: &'a str,
    pub required: bool,
    pub prompt: Option<&'a calcite_nbt::Tag>,
}

pub fn code_of_conduct(text: &str) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::with_capacity(text.len() + 4);
    write_varint(&mut out, clientbound::CODE_OF_CONDUCT);
    write_utf(&mut out, text, MAX_STRING)?;
    Ok(out)
}

pub fn resource_pack_push(push: &ResourcePackPush) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::RESOURCE_PACK_PUSH);
    out.extend_from_slice(&push.id.to_be_bytes());
    write_utf(&mut out, push.url, MAX_STRING)?;
    write_utf(&mut out, push.hash, MAX_PACK_HASH)?;
    out.push(u8::from(push.required));
    out.push(u8::from(push.prompt.is_some()));
    if let Some(prompt) = push.prompt {
        calcite_nbt::write_any(Some(prompt), &mut out);
    }
    Ok(out)
}

pub fn bug_report_link(link: &str) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::SERVER_LINKS);
    write_varint(&mut out, 1);
    out.push(1);
    write_varint(&mut out, BUG_REPORT_LINK);
    write_utf(&mut out, link, MAX_STRING)?;
    Ok(out)
}

/// The channel of Fabric API's registry sync (`fabric-registry-sync-v0`).
pub const FABRIC_REGISTRY_SYNC_CHANNEL: &str = "fabric:registry/sync";

/// Fabric's registry sync: the raw id of every entry of the given registries, so that a modded Fabric client
/// renumbers its own registries to match the server's. Each registry is `(name, entries in raw id order)`.
///
/// The layout is `RegistrySyncPayload`'s: registries grouped by namespace, each registry's entries grouped by
/// namespace and then into runs of consecutive raw ids, a run giving its first id as the distance from the last id
/// written in that registry. The `minecraft` namespace is written as an empty string.
pub fn fabric_registry_sync(registries: &[(&str, &[&str])]) -> Result<Vec<u8>, EncodeError> {
    fn namespace_of(id: &str) -> (&str, &str) {
        id.split_once(':').unwrap_or(("minecraft", id))
    }
    fn optimized(namespace: &str) -> &str {
        if namespace == "minecraft" { "" } else { namespace }
    }
    let mut out = Vec::new();
    write_varint(&mut out, clientbound::CUSTOM_PAYLOAD);
    write_utf(&mut out, FABRIC_REGISTRY_SYNC_CHANNEL, MAX_STRING)?;
    let mut groups: Vec<(&str, Vec<(&str, &[&str])>)> = Vec::new();
    for &(name, entries) in registries {
        let (namespace, path) = namespace_of(name);
        match groups.iter_mut().find(|(group, _)| *group == namespace) {
            Some((_, members)) => members.push((path, entries)),
            None => groups.push((namespace, vec![(path, entries)])),
        }
    }
    write_varint(&mut out, groups.len() as i32);
    for (namespace, members) in &groups {
        write_utf(&mut out, optimized(namespace), MAX_STRING)?;
        write_varint(&mut out, members.len() as i32);
        for (path, entries) in members {
            write_utf(&mut out, path, MAX_STRING)?;
            // Attributes: only OPTIONAL (bit 0) is sent, and these registries are required.
            out.push(0);
            let mut by_namespace: Vec<(&str, Vec<(i32, &str)>)> = Vec::new();
            for (raw, entry) in entries.iter().enumerate() {
                let (namespace, path) = namespace_of(entry);
                let raw = raw as i32;
                match by_namespace.iter_mut().find(|(group, _)| *group == namespace) {
                    Some((_, ids)) => ids.push((raw, path)),
                    None => by_namespace.push((namespace, vec![(raw, path)])),
                }
            }
            write_varint(&mut out, by_namespace.len() as i32);
            let mut last = 0;
            for (namespace, ids) in &by_namespace {
                write_utf(&mut out, optimized(namespace), MAX_STRING)?;
                let mut runs: Vec<&[(i32, &str)]> = Vec::new();
                let mut start = 0;
                for index in 1..=ids.len() {
                    if index == ids.len() || ids[index].0 != ids[index - 1].0 + 1 {
                        runs.push(&ids[start..index]);
                        start = index;
                    }
                }
                write_varint(&mut out, runs.len() as i32);
                for run in runs {
                    write_varint(&mut out, run[0].0 - last);
                    write_varint(&mut out, run.len() as i32);
                    for &(raw, path) in run {
                        write_utf(&mut out, path, MAX_STRING)?;
                        last = raw;
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod fabric_registry_sync_tests {
    use super::*;

    /// `RegistrySyncPayload.read`, as Fabric's client decodes the packet.
    fn decode(body: &[u8]) -> Vec<(String, Vec<(String, i32)>)> {
        let mut reader = Reader::new(body);
        assert_eq!(reader.varint().unwrap(), clientbound::CUSTOM_PAYLOAD);
        assert_eq!(reader.utf(MAX_STRING).unwrap(), FABRIC_REGISTRY_SYNC_CHANNEL);
        let full = |namespace: String| if namespace.is_empty() { "minecraft".to_owned() } else { namespace };
        let mut registries = Vec::new();
        for _ in 0..reader.varint().unwrap() {
            let namespace = full(reader.utf(MAX_STRING).unwrap());
            for _ in 0..reader.varint().unwrap() {
                let name = format!("{namespace}:{}", reader.utf(MAX_STRING).unwrap());
                assert_eq!(reader.u8().unwrap(), 0);
                let mut entries = Vec::new();
                let mut last = 0;
                for _ in 0..reader.varint().unwrap() {
                    let entry_namespace = full(reader.utf(MAX_STRING).unwrap());
                    for _ in 0..reader.varint().unwrap() {
                        let mut raw = last + reader.varint().unwrap();
                        for _ in 0..reader.varint().unwrap() {
                            entries.push((format!("{entry_namespace}:{}", reader.utf(MAX_STRING).unwrap()), raw));
                            last = raw;
                            raw += 1;
                        }
                    }
                }
                registries.push((name, entries));
            }
        }
        registries
    }

    #[test]
    fn round_trips_through_fabrics_reader() {
        let blocks = ["minecraft:air", "minecraft:stone", "farmersdelight:stove", "minecraft:dirt", "farmersdelight:basket", "farmersdelight:skillet"];
        let items = ["minecraft:air", "farmersdelight:knife"];
        let body = fabric_registry_sync(&[("minecraft:block", &blocks), ("minecraft:item", &items), ("mymod:thing", &["mymod:a"])]).unwrap();
        let decoded = decode(&body);
        let expected = |entries: &[&str]| entries.iter().enumerate().map(|(raw, name)| ((*name).to_owned(), raw as i32)).collect::<Vec<_>>();
        let mut found: Vec<_> = decoded.into_iter().map(|(name, mut entries)| {
            entries.sort_by_key(|(_, raw)| *raw);
            (name, entries)
        }).collect();
        found.sort();
        assert_eq!(found, vec![
            ("minecraft:block".to_owned(), expected(&blocks)),
            ("minecraft:item".to_owned(), expected(&items)),
            ("mymod:thing".to_owned(), expected(&["mymod:a"])),
        ]);
    }
}
