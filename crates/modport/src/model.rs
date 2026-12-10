//! Reading mod jars: loader metadata, entrypoints, mixin configurations, nested jars and the classes themselves.

use std::collections::{HashMap, HashSet};

use calcite_gamefiles::zip::ZipArchive;
use calcite_modkit::Loader;

use crate::classfile::{self, AnnotationValue, ClassFile};

#[derive(Clone, Debug)]
pub enum Entry {
    Initializer(String),
    ModClass(String),
    Subscriber(String),
    /// A program (`static main(String[])`) that runs only when asked for, such as Calcite's data extractors
    /// (`calcite:main` entrypoints in `fabric.mod.json`).
    Main(String),
}

pub struct ModJar {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: Loader,
    pub source: String,
    pub classes: Vec<ClassFile>,
    pub entrypoints: Vec<Entry>,
    /// Mixin classes that apply on a dedicated server.
    pub mixins: HashSet<String>,
    /// Mixin classes for the client only, which a server never loads.
    pub client_mixins: HashSet<String>,
    /// Mixin config plugins: code that decides at run time which mixins apply.
    pub mixin_plugins: Vec<String>,
    pub client_only: bool,
    pub data_files: usize,
    pub problems: Vec<String>,
    pub class_bytes: usize,
    /// A library mods call into (such as Gson or Guava from the vanilla server), converted only as far as it is reached.
    pub library: bool,
    /// An API Calcite implements itself (Fabric API), not converted.
    pub provided: bool,
    /// Files other than classes that a server uses: data packs (`data/`), server-side translations, config defaults
    /// and other files the mod reads from its own jar. Client assets are left out.
    pub resources: Vec<(String, Vec<u8>)>,
}

/// Whether a jar file is a resource the converted mod keeps.
fn kept_resource(name: &str) -> bool {
    if name.starts_with("META-INF/") {
        return name.starts_with("META-INF/services/");
    }
    if let Some(rest) = name.strip_prefix("assets/") {
        // Translations and files directly in assets/ (a mod's own logo or data, which server code may read); the rest
        // of assets/ is textures, models and sounds for the client.
        return !rest.contains('/') || rest.split('/').nth(1) == Some("lang");
    }
    !name.ends_with(".class") && !name.ends_with(".jar") && !name.ends_with(".jarinjar") && !name.ends_with(".ogg")
}

/// Mod ids whose API Calcite provides itself, so their jars are not converted.
const PROVIDED: &[&str] = &["mixinextras", "fabricloader", "fabric-loader", "java", "minecraft"];

fn json_strings(value: Option<&serde_json::Value>) -> Vec<(String, Option<String>)> {
    match value {
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                serde_json::Value::String(text) => Some((text.clone(), None)),
                serde_json::Value::Object(object) => {
                    let text = object.get("value").or_else(|| object.get("config")).and_then(|value| value.as_str())?;
                    let environment = object.get("environment").and_then(|value| value.as_str()).map(str::to_owned);
                    Some((text.to_owned(), environment))
                }
                _ => None,
            })
            .collect(),
        Some(serde_json::Value::String(text)) => vec![(text.clone(), None)],
        _ => Vec::new(),
    }
}

fn manifest_version(archive: &ZipArchive) -> Option<String> {
    let entry = archive.entry("META-INF/MANIFEST.MF")?;
    let text = String::from_utf8_lossy(&archive.read(entry).ok()?).into_owned();
    text.lines().find_map(|line| line.strip_prefix("Implementation-Version:").map(|version| version.trim().to_owned()))
}

/// Reads a jar and the mods nested inside it.
pub fn read_jar(source: &str, bytes: Vec<u8>, out: &mut Vec<ModJar>) -> Result<(), String> {
    let archive = ZipArchive::from_bytes(bytes)?;
    let text = |name: &str| archive.entry(name).and_then(|entry| archive.read(entry).ok()).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let mut jar = ModJar {
        id: String::new(),
        name: String::new(),
        version: String::new(),
        loader: Loader::Fabric,
        source: source.to_owned(),
        classes: Vec::new(),
        entrypoints: Vec::new(),
        mixins: HashSet::new(),
        client_mixins: HashSet::new(),
        mixin_plugins: Vec::new(),
        client_only: false,
        data_files: 0,
        problems: Vec::new(),
        class_bytes: 0,
        library: false,
        provided: false,
        resources: Vec::new(),
    };
    let mut configs: Vec<(String, Option<String>)> = Vec::new();
    let mut nested: Vec<String> = Vec::new();
    if let Some(metadata) = text("fabric.mod.json") {
        let metadata: serde_json::Value = serde_json::from_str(&strip_comments(&metadata)).map_err(|error| format!("fabric.mod.json: {error}"))?;
        jar.id = metadata["id"].as_str().unwrap_or_default().to_owned();
        jar.name = metadata["name"].as_str().unwrap_or(&jar.id).to_owned();
        jar.version = metadata["version"].as_str().unwrap_or_default().to_owned();
        jar.client_only = metadata["environment"].as_str() == Some("client");
        for key in ["main", "server"] {
            for (class, _) in json_strings(metadata["entrypoints"].get(key)) {
                let class = class.split("::").next().unwrap_or_default().replace('.', "/");
                jar.entrypoints.push(Entry::Initializer(class));
            }
        }
        for (class, _) in json_strings(metadata["entrypoints"].get("calcite:main")) {
            jar.entrypoints.push(Entry::Main(class.replace('.', "/")));
        }
        configs = json_strings(metadata.get("mixins"));
        nested = metadata["jars"].as_array().map(|jars| jars.iter().filter_map(|jar| jar["file"].as_str().map(str::to_owned)).collect()).unwrap_or_default();
    } else if let Some(metadata) = text("quilt.mod.json") {
        let metadata: serde_json::Value = serde_json::from_str(&metadata).map_err(|error| format!("quilt.mod.json: {error}"))?;
        let loader = &metadata["quilt_loader"];
        jar.loader = Loader::Quilt;
        jar.id = loader["id"].as_str().unwrap_or_default().to_owned();
        jar.name = loader["metadata"]["name"].as_str().unwrap_or(&jar.id).to_owned();
        jar.version = loader["version"].as_str().unwrap_or_default().to_owned();
        for key in ["init", "server_init"] {
            for (class, _) in json_strings(loader["entrypoints"].get(key)) {
                jar.entrypoints.push(Entry::Initializer(class.replace('.', "/")));
            }
        }
        configs = json_strings(metadata.get("mixin"));
    } else if let Some(metadata) = text("META-INF/neoforge.mods.toml").map(|text| (Loader::NeoForge, text)).or_else(|| text("META-INF/mods.toml").map(|text| (Loader::Forge, text))) {
        let (loader, metadata) = metadata;
        jar.loader = loader;
        let parsed: toml::Value = toml::from_str(&metadata).map_err(|error| format!("mods.toml: {error}"))?;
        let first = parsed.get("mods").and_then(|mods| mods.as_array()).and_then(|mods| mods.first());
        jar.id = first.and_then(|first| first.get("modId")).and_then(|id| id.as_str()).unwrap_or_default().to_owned();
        jar.name = first.and_then(|first| first.get("displayName")).and_then(|name| name.as_str()).unwrap_or(&jar.id).to_owned();
        jar.version = first.and_then(|first| first.get("version")).and_then(|version| version.as_str()).unwrap_or_default().to_owned();
        if jar.version.contains("${") {
            jar.version = manifest_version(&archive).unwrap_or_default();
        }
        if let Some(mixins) = parsed.get("mixins").and_then(|mixins| mixins.as_array()) {
            for mixin in mixins {
                if let Some(config) = mixin.get("config").and_then(|config| config.as_str()) {
                    configs.push((config.to_owned(), None));
                }
            }
        }
        if let Some(manifest) = text("META-INF/MANIFEST.MF")
            && let Some(line) = manifest.lines().find_map(|line| line.strip_prefix("MixinConfigs:"))
        {
            configs.extend(line.split(',').map(|config| (config.trim().to_owned(), None)));
        }
    } else {
        // A plain library jar nested in a mod: its classes belong to the mod that ships it.
        jar.id = source.rsplit('/').next().unwrap_or(source).trim_end_matches(".jar").to_owned();
        jar.name = jar.id.clone();
    }
    if PROVIDED.contains(&jar.id.as_str()) {
        return Ok(());
    }
    for (config, environment) in configs {
        let Some(body) = text(&config) else {
            jar.problems.push(format!("mixin config {config} is missing"));
            continue;
        };
        let parsed: serde_json::Value = match serde_json::from_str(&strip_comments(&body)) {
            Ok(parsed) => parsed,
            Err(error) => {
                jar.problems.push(format!("mixin config {config}: {error}"));
                continue;
            }
        };
        let package = parsed["package"].as_str().unwrap_or_default().replace('.', "/");
        if let Some(plugin) = parsed["plugin"].as_str() {
            jar.mixin_plugins.push(plugin.to_owned());
        }
        let client_config = environment.as_deref() == Some("client");
        for (key, client) in [("mixins", client_config), ("common", client_config), ("server", false), ("client", true)] {
            for (name, _) in json_strings(parsed.get(key)) {
                let class = format!("{package}/{}", name.replace('.', "/"));
                if client {
                    jar.client_mixins.insert(class);
                } else {
                    jar.mixins.insert(class);
                }
            }
        }
    }
    let mut nested_jars = Vec::new();
    for entry in archive.entries() {
        if entry.is_directory() {
            continue;
        }
        if entry.name.ends_with(".class") && !entry.name.ends_with("module-info.class") && !entry.name.starts_with("META-INF/versions/") {
            let bytes = archive.read(entry)?;
            jar.class_bytes += bytes.len();
            match classfile::parse(&bytes) {
                Ok(class) => jar.classes.push(class),
                Err(error) => jar.problems.push(format!("{}: {error}", entry.name)),
            }
        } else if entry.name.ends_with(".jar") || entry.name.ends_with(".jarinjar") || nested.contains(&entry.name) {
            nested_jars.push(entry.name.clone());
        } else if kept_resource(&entry.name) {
            if entry.name.starts_with("data/") {
                jar.data_files += 1;
            }
            jar.resources.push((entry.name.clone(), archive.read(entry)?));
        }
    }
    if matches!(jar.loader, Loader::NeoForge | Loader::Forge) {
        find_forge_entrypoints(&mut jar);
    }
    // Fabric API itself: Calcite provides its events and helpers natively, wired to the game, so it is not converted.
    if !jar.classes.is_empty() && jar.classes.iter().all(|class| class.name.starts_with("net/fabricmc/fabric/")) {
        jar.problems.push("provided by Calcite (Fabric API)".to_owned());
        jar.provided = true;
    }
    let mut seen = HashSet::new();
    for name in nested_jars {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Some(entry) = archive.entry(&name) else {
            continue;
        };
        let bytes = archive.read(entry)?;
        let before = out.len();
        if let Err(error) = read_jar(&format!("{source}!/{name}"), bytes, out) {
            jar.problems.push(format!("nested {name}: {error}"));
        }
        // A nested plain library merges into its mod rather than standing alone.
        if out.len() == before + 1 && out[before].entrypoints.is_empty() && out[before].mixins.is_empty() && !has_metadata(&out[before]) {
            let library = out.pop().expect("just pushed");
            jar.class_bytes += library.class_bytes;
            jar.classes.extend(library.classes);
        }
    }
    out.push(jar);
    Ok(())
}

fn has_metadata(jar: &ModJar) -> bool {
    !jar.version.is_empty()
}

const MOD_ANNOTATIONS: &[&str] = &["Lnet/neoforged/fml/common/Mod;", "Lnet/minecraftforge/fml/common/Mod;"];
const SUBSCRIBER_ANNOTATIONS: &[&str] = &[
    "Lnet/neoforged/fml/common/EventBusSubscriber;",
    "Lnet/neoforged/fml/common/Mod$EventBusSubscriber;",
    "Lnet/minecraftforge/fml/common/Mod$EventBusSubscriber;",
];

fn find_forge_entrypoints(jar: &mut ModJar) {
    for class in &jar.classes {
        for annotation in &class.annotations {
            if MOD_ANNOTATIONS.contains(&annotation.descriptor.as_str()) {
                let server_side = annotation.get("dist").is_none_or(|dist| dist.items().iter().any(|item| matches!(item, AnnotationValue::Enum(_, name) if name == "DEDICATED_SERVER")));
                if server_side {
                    jar.entrypoints.push(Entry::ModClass(class.name.clone()));
                }
            } else if SUBSCRIBER_ANNOTATIONS.contains(&annotation.descriptor.as_str()) {
                let client_only = annotation.get("value").is_some_and(|dist| dist.items().iter().all(|item| matches!(item, AnnotationValue::Enum(_, name) if name == "CLIENT")));
                if !client_only {
                    jar.entrypoints.push(Entry::Subscriber(class.name.clone()));
                }
            }
        }
    }
}

/// Fabric's metadata allows comments, which serde_json does not.
fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match (c, chars.peek()) {
            ('"', _) => {
                in_string = true;
                out.push(c);
            }
            ('/', Some('/')) => {
                for next in chars.by_ref() {
                    if next == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                chars.next();
                let mut last = ' ';
                for next in chars.by_ref() {
                    if last == '*' && next == '/' {
                        break;
                    }
                    last = next;
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Every class of every mod being converted, by name.
pub struct Batch {
    pub mods: Vec<ModJar>,
    pub index: HashMap<String, (usize, usize)>,
}

/// Keeps one copy of each mod, the newest, as Fabric Loader does when several mods ship the same library.
pub fn dedupe(mods: Vec<ModJar>) -> Vec<ModJar> {
    let mut kept: Vec<ModJar> = Vec::new();
    for jar in mods {
        match kept.iter().position(|existing| existing.id == jar.id) {
            Some(index) if version_key(&jar.version) > version_key(&kept[index].version) => kept[index] = jar,
            Some(_) => {}
            None => kept.push(jar),
        }
    }
    kept
}

fn version_key(version: &str) -> Vec<u64> {
    version.split(|c: char| !c.is_ascii_digit()).filter(|part| !part.is_empty()).map(|part| part.parse().unwrap_or(0)).collect()
}

impl Batch {
    pub fn new(mods: Vec<ModJar>) -> Batch {
        let mut index = HashMap::new();
        for (mod_index, jar) in mods.iter().enumerate() {
            for (class_index, class) in jar.classes.iter().enumerate() {
                index.entry(class.name.clone()).or_insert((mod_index, class_index));
            }
        }
        Batch { mods, index }
    }

    pub fn class(&self, name: &str) -> Option<&ClassFile> {
        self.index.get(name).map(|(mod_index, class_index)| &self.mods[*mod_index].classes[*class_index])
    }

    pub fn module(&self, mod_index: usize) -> String {
        module_name(&self.mods[mod_index].id, mod_index)
    }

    pub fn class_path(&self, name: &str) -> Option<String> {
        let (mod_index, class_index) = self.index.get(name)?;
        Some(format!("crate::{}::c{class_index}", self.module(*mod_index)))
    }

    /// Finds the class in a mod's hierarchy that declares a method with code, walking superclasses then interfaces.
    pub fn resolve_method(&self, owner: &str, name: &str, descriptor: &str) -> Option<(String, usize)> {
        let mut pending = vec![owner.to_owned()];
        let mut seen = HashSet::new();
        while let Some(class_name) = pending.pop() {
            if !seen.insert(class_name.clone()) {
                continue;
            }
            // Classes outside the batch (java/lang/Object above every class) have nothing to resolve to: keep looking
            // in the interfaces still pending, which may hold a default method.
            let Some(class) = self.class(&class_name) else {
                continue;
            };
            if let Some(index) = class.methods.iter().position(|method| method.name == name && method.descriptor == descriptor && method.code.is_some()) {
                return Some((class_name, index));
            }
            pending.extend(class.interfaces.iter().rev().cloned());
            if let Some(super_name) = &class.super_name {
                pending.push(super_name.clone());
            }
        }
        None
    }

    /// The class that declares a field, walking up from the class a field instruction names.
    pub fn field_owner(&self, owner: &str, name: &str) -> Option<String> {
        let mut current = owner.to_owned();
        loop {
            let class = self.class(&current)?;
            if class.fields.iter().any(|field| field.name == name) {
                return Some(current);
            }
            for interface in &class.interfaces {
                if self.class(interface).is_some_and(|interface| interface.fields.iter().any(|field| field.name == name)) {
                    return Some(interface.clone());
                }
            }
            current = class.super_name.clone()?;
        }
    }

    /// The first class outside the batch in a class's superclass chain.
    /// Whether a class of the batch at or below `owner` has code for the method: then a call through `owner` (an
    /// abstract class or interface that leaves the method to an outside interface such as `Iterator`) reaches the
    /// batch's own code at run time.
    pub fn implemented_at_or_below(&self, owner: &str, name: &str, descriptor: &str) -> bool {
        const ACC_ABSTRACT: u16 = 0x0400;
        self.mods.iter().flat_map(|jar| jar.classes.iter()).any(|class| {
            class.methods.iter().any(|method| method.name == name && method.descriptor == descriptor && method.access & ACC_ABSTRACT == 0) && self.is_subtype(&class.name, owner)
        })
    }

    /// Whether `class` is `ancestor` or extends or implements it, through the batch's classes.
    pub fn is_subtype(&self, class: &str, ancestor: &str) -> bool {
        let mut pending = vec![class.to_owned()];
        let mut seen = std::collections::HashSet::new();
        while let Some(current) = pending.pop() {
            if current == ancestor {
                return true;
            }
            if !seen.insert(current.clone()) {
                continue;
            }
            if let Some(found) = self.class(&current) {
                pending.extend(found.super_name.iter().cloned());
                pending.extend(found.interfaces.iter().cloned());
            }
        }
        false
    }

    pub fn outside_ancestor(&self, owner: &str) -> String {
        let mut current = owner.to_owned();
        while let Some(class) = self.class(&current) {
            match &class.super_name {
                Some(super_name) => current = super_name.clone(),
                None => return "java/lang/Object".to_owned(),
            }
        }
        current
    }
}

pub fn module_name(id: &str, index: usize) -> String {
    let clean: String = id.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    format!("m{index}_{clean}")
}

/// Reads a plain Java library (no mod metadata) whose code converted mods may call.
pub fn read_library(source: &str, bytes: Vec<u8>) -> Result<ModJar, String> {
    let archive = ZipArchive::from_bytes(bytes)?;
    let name = source.rsplit('/').next().unwrap_or(source).trim_end_matches(".jar");
    let (id, version) = match name.rfind('-') {
        Some(at) if name[at + 1..].starts_with(|c: char| c.is_ascii_digit()) => (&name[..at], &name[at + 1..]),
        _ => (name, ""),
    };
    let mut jar = ModJar {
        id: format!("library:{id}"),
        name: id.to_owned(),
        version: version.to_owned(),
        loader: Loader::Fabric,
        source: source.to_owned(),
        classes: Vec::new(),
        entrypoints: Vec::new(),
        mixins: HashSet::new(),
        client_mixins: HashSet::new(),
        mixin_plugins: Vec::new(),
        client_only: false,
        data_files: 0,
        problems: Vec::new(),
        class_bytes: 0,
        library: true,
        provided: false,
        resources: Vec::new(),
    };
    // The vanilla server jar contributes only the packages converted like a library.
    let server = id == "server";
    // The classes Calcite answers itself, read only for their constants (`constants::fold`).
    let mut natives = Vec::new();
    for entry in archive.entries() {
        // The game's version, which `SharedConstants.tryDetectVersion` reads.
        if server && entry.name == "version.json" {
            jar.resources.push((entry.name.clone(), archive.read(entry)?));
            continue;
        }
        if entry.is_directory() || !entry.name.ends_with(".class") || entry.name.ends_with("module-info.class") || entry.name.starts_with("META-INF/") {
            continue;
        }
        if id == "brigadier" {
            let class = entry.name.trim_end_matches(".class");
            if crate::BRIGADIER_NATIVE.iter().any(|native| class == *native || class.starts_with(&format!("{native}$")) || (native.ends_with('/') && class.starts_with(native))) {
                continue;
            }
        }
        if server {
            let class = entry.name.trim_end_matches(".class");
            if !crate::vanilla_converted(class) {
                if class.starts_with("net/minecraft/")
                    && let Ok(parsed) = classfile::parse(&archive.read(entry)?)
                {
                    natives.push(parsed);
                }
                continue;
            }
        }
        let bytes = archive.read(entry)?;
        jar.class_bytes += bytes.len();
        match classfile::parse(&bytes) {
            Ok(mut class) if server && (crate::VANILLA_REPLACED_INIT.contains(&class.name.as_str()) || crate::VANILLA_REPLACED_METHODS.iter().any(|(owner, _)| *owner == class.name)) => {
                let replaced_init = crate::VANILLA_REPLACED_INIT.contains(&class.name.as_str());
                let name = class.name.clone();
                class.methods.retain(|method| !(replaced_init && method.name == "<clinit>") && !crate::VANILLA_REPLACED_METHODS.contains(&(name.as_str(), method.name.as_str())));
                jar.classes.push(class);
            }
            Ok(class) => jar.classes.push(class),
            Err(error) => jar.problems.push(format!("{}: {error}", entry.name)),
        }
    }
    if server {
        let constants = crate::constants::fold(&natives, &jar.classes);
        jar.resources.push((crate::constants::RESOURCE.to_owned(), constants.into_bytes()));
    }
    Ok(jar)
}
