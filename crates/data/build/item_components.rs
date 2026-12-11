use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use calcite_nbt::{Compound, Tag, write_any};

use crate::read_json;
use crate::wire::registry_ids;

pub fn generate(
    reports: &Path,
    registries: &Map<String, Value>,
    out_dir: &Path,
    out: &mut String,
) -> PathBuf {
    let dir = reports.join("minecraft/components/item");
    let mut items: Vec<(String, u32)> = registry_ids(registries, "minecraft:item")
        .into_iter()
        .collect();
    items.sort_by_key(|(_, id)| *id);
    // A modded build's mod items: the converted game wrote their components (`Reports.java`).
    let mod_items = out_dir.join("mod_item_components.json");
    let mod_items = if mod_items.exists() { read_json(&mod_items) } else { Map::new() };
    let mut bytes = Vec::new();
    let mut ranges = Vec::new();
    for (index, (name, id)) in items.iter().enumerate() {
        assert_eq!(*id as usize, index, "item ids are contiguous");
        let file;
        let components = match name.strip_prefix("minecraft:") {
            Some(path) => {
                file = read_json(&dir.join(format!("{path}.json")));
                file.get("components").unwrap_or_else(|| panic!("{name} has no components report"))
            }
            None => mod_items
                .get(name)
                .and_then(|report| report.get("components"))
                .unwrap_or_else(|| panic!("{name} is a mod item whose components the converted game could not write (see the build output)")),
        };
        let start = bytes.len();
        write_any(Some(&tag(components)), &mut bytes);
        ranges.push((start as u32, bytes.len() as u32));
    }
    fs::write(out_dir.join("item_components.bin"), &bytes).expect("OUT_DIR is writable");
    writeln!(
        out,
        "pub static ITEM_COMPONENT_RANGES: [(u32, u32); {}] = {ranges:?};",
        ranges.len()
    )
    .unwrap();
    writeln!(
        out,
        "pub static ITEM_COMPONENT_BYTES: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/item_components.bin\"));"
    )
    .unwrap();
    dir
}

fn tag(value: &Value) -> Tag {
    match value {
        Value::Bool(flag) => Tag::Byte(i8::from(*flag)),
        Value::Number(number) => match number.as_i64() {
            Some(whole) => match i32::try_from(whole) {
                Ok(int) => Tag::Int(int),
                Err(_) => Tag::Long(whole),
            },
            None => Tag::Double(number.as_f64().expect("JSON numbers are finite")),
        },
        Value::String(text) => Tag::String(text.clone()),
        Value::Array(list) => Tag::List(list.iter().map(tag).collect()),
        Value::Object(fields) => {
            let mut compound = Compound::new();
            for (key, field) in fields {
                compound.insert(key.clone(), tag(field));
            }
            Tag::Compound(compound)
        }
        Value::Null => panic!("component reports have no nulls"),
    }
}
