//! Fabric's resource loader API (`ResourceLoader`, `DataResourceLoader`) and the resource manager mods' reload
//! listeners read. The data mods ship in their jars (`data/<namespace>/...`) is what the manager serves, so a mod
//! that loads its own data files (translations, recipes of its own format, config defaults) sees them as on a
//! modded server. Listeners run once the mods have started, as the first data load happens.

use crate::class::JResult;
use crate::jdk::{Native, boolean, new_list, string};
use crate::mc::{Mc, value};
use crate::rt::{ModState, Rt};
use crate::value::{Kind, Obj, Value};

/// A reload listener a mod registered.
pub struct Listener {
    pub id: String,
    pub listener: Obj,
    pub mod_index: usize,
}

fn identifier_text(rt: &mut Rt<'_>, value: &Value) -> String {
    value.r().map(|obj| crate::jdk::text_of(rt, &obj)).unwrap_or_default()
}

fn register(rt: &mut Rt<'_>, id: &Value, listener: Obj) {
    let id = identifier_text(rt, id);
    let mod_index = rt.state.current;
    rt.state.reload_listeners.push(Listener { id, listener, mod_index });
}

/// Every data file in the mods' jars, as (`namespace:path` without the `data/<namespace>/` prefix, mod index, path in
/// the jar).
fn data_files(state: &ModState) -> Vec<(String, usize, &'static str)> {
    let mut out = Vec::new();
    for (index, def) in state.mods.iter().enumerate() {
        for (path, _) in def.resources {
            if let Some(rest) = path.strip_prefix("data/")
                && let Some((namespace, file)) = rest.split_once('/')
            {
                out.push((format!("{namespace}:{file}"), index, *path));
            }
        }
    }
    out.sort_by(|left, right| left.0.cmp(&right.0));
    out
}

fn resource(mod_index: usize, path: &'static str) -> Value {
    value(Mc::Resource(mod_index, path))
}

/// Runs every registered listener's `reload`, completing the futures it chains on the server thread.
pub fn run_listeners(state: &mut ModState, host: &mut dyn crate::Host) -> Vec<String> {
    let mut errors = Vec::new();
    let count = state.reload_listeners.len();
    for index in 0..count {
        let (listener, mod_index, id) = {
            let entry = &state.reload_listeners[index];
            (entry.listener.clone(), entry.mod_index, entry.id.clone())
        };
        state.current = mod_index;
        let mut rt = Rt::new(state, host);
        let shared = value(Mc::ReloadState);
        let executor = Value::of(Obj::new(Kind::Opaque("java/util/concurrent/ScheduledThreadPoolExecutor".to_owned())));
        let barrier = value(Mc::ReloadBarrier);
        let result = rt.invoke(
            crate::Call::Interface,
            "net/minecraft/server/packs/resources/PreparableReloadListener",
            "reload",
            "(Lnet/minecraft/server/packs/resources/PreparableReloadListener$SharedState;Ljava/util/concurrent/Executor;Lnet/minecraft/server/packs/resources/PreparableReloadListener$PreparationBarrier;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;",
            &[Value::of(listener), shared, executor.clone(), barrier, executor],
        );
        if let Err(thrown) = result {
            let name = rt.state.mods.get(mod_index).map_or("?", |def| def.id);
            errors.push(format!("{name} failed reloading data ({id}): {}", rt.describe(&thrown)));
        }
    }
    errors
}

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        ("net/fabricmc/fabric/api/resource/v1/ResourceLoader", "get") => |_, _, _| Ok(value(Mc::ResourceLoader)),
        ("net/fabricmc/fabric/api/resource/v1/DataResourceLoader", "get") => |_, _, _| Ok(value(Mc::ResourceLoader)),
        ("net/fabricmc/fabric/api/resource/v1/ResourceLoader" | "net/fabricmc/fabric/api/resource/v1/DataResourceLoader", "registerReloadListener" | "registerReloader") => |rt, descriptor, args| {
            let given = args[2].r().ok_or_else(|| rt.null_pointer())?;
            // `DataResourceLoader.registerReloadListener(id, Function<HolderLookup.Provider, listener>)` builds it.
            let listener = if descriptor.contains("Ljava/util/function/Function;") {
                let made = rt.call_functional(&given, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[value(Mc::MinecraftValue("HolderLookup.Provider"))])?;
                made.r().ok_or_else(|| rt.null_pointer())?
            } else {
                given
            };
            register(rt, &args[1], listener);
            Ok(Value::Void)
        },
        ("net/fabricmc/fabric/api/resource/v1/ResourceLoader" | "net/fabricmc/fabric/api/resource/v1/DataResourceLoader", "addListenerOrdering") => |_, _, _| Ok(Value::Void),
        // Built-in packs ship with the mod's data already; there is nothing extra to switch on.
        ("net/fabricmc/fabric/api/resource/v1/ResourceLoader", "registerBuiltinPack") => |_, _, _| Ok(boolean(true)),
        ("net/minecraft/server/packs/resources/PreparableReloadListener$SharedState", "resourceManager") => |_, _, _| Ok(value(Mc::ResourceManager)),
        ("net/minecraft/server/packs/resources/PreparableReloadListener$PreparationBarrier", "wait") => |_, _, args| Ok(Value::of(Obj::new(Kind::Future(Some(args[1].clone()))))),
        ("net/minecraft/server/packs/resources/ResourceManager" | "net/minecraft/server/packs/resources/ResourceProvider" | "net/minecraft/server/packs/resources/CloseableResourceManager", _) => return manager_method(name, descriptor),
        ("net/minecraft/server/packs/resources/Resource", "open") => |rt, _, args| open(rt, args),
        ("net/minecraft/server/packs/resources/Resource", "openAsReader") => |rt, _, args| open(rt, args),
        ("net/minecraft/server/packs/resources/Resource", "sourcePackId") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Resource(index, _) => Ok(string(rt.state.mods.get(index).map_or("", |def| def.id))),
            _ => Ok(string("")),
        },
        ("net/minecraft/server/packs/resources/Resource", "isBuiltin") => |_, _, _| Ok(boolean(true)),
        _ => return None,
    };
    Some(native)
}

fn open(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
    match crate::mc::this_handle(rt, args)? {
        Mc::Resource(index, path) => {
            let bytes = rt.state.mods.get(index).and_then(|def| def.resource(path)).unwrap_or_default();
            Ok(crate::bytes::input(bytes.to_vec()))
        }
        _ => Err(rt.null_pointer()),
    }
}

/// Splits `namespace:path` and checks a listed file is under `directory`.
fn under(id: &str, directory: &str) -> bool {
    let path = id.split_once(':').map_or(id, |(_, path)| path);
    path.starts_with(&format!("{}/", directory.trim_end_matches('/')))
}

fn accepted(rt: &mut Rt<'_>, filter: &Value, id: &str) -> JResult<bool> {
    match filter.r() {
        Some(predicate) => Ok(rt.call_functional(&predicate, "test", "(Ljava/lang/Object;)Z", &[value(Mc::Identifier(id.to_owned()))])?.z()),
        None => Ok(true),
    }
}

fn manager_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "getNamespaces" => |rt, _, _| {
            let mut namespaces: Vec<String> = data_files(rt.state).into_iter().filter_map(|(id, _, _)| id.split_once(':').map(|(namespace, _)| namespace.to_owned())).collect();
            namespaces.dedup();
            Ok(Value::of(Obj::new(Kind::Set(namespaces.into_iter().map(string).collect()))))
        },
        "getResource" => |rt, _, args| {
            let wanted = identifier_text(rt, &args[1]);
            // The last pack wins, as in a pack stack.
            let found = data_files(rt.state).into_iter().filter(|(id, _, _)| *id == wanted).last();
            Ok(Value::of(Obj::new(Kind::Optional(found.and_then(|(_, index, path)| resource(index, path).r())))))
        },
        "getResourceStack" => |rt, _, args| {
            let wanted = identifier_text(rt, &args[1]);
            let stack: Vec<Value> = data_files(rt.state).into_iter().filter(|(id, _, _)| *id == wanted).map(|(_, index, path)| resource(index, path)).collect();
            Ok(new_list(stack))
        },
        "getResourceOrThrow" => |rt, _, args| {
            let wanted = identifier_text(rt, &args[1]);
            match data_files(rt.state).into_iter().filter(|(id, _, _)| *id == wanted).last() {
                Some((_, index, path)) => Ok(resource(index, path)),
                None => Err(rt.throwable("java/io/FileNotFoundException", Some(wanted))),
            }
        },
        "openAsReader" | "open" => |rt, _, args| {
            let wanted = identifier_text(rt, &args[1]);
            match data_files(rt.state).into_iter().filter(|(id, _, _)| *id == wanted).last() {
                Some((_, index, path)) => open(rt, &[resource(index, path)]),
                None => Err(rt.throwable("java/io/FileNotFoundException", Some(wanted))),
            }
        },
        "listResources" => |rt, _, args| {
            let directory = crate::jdk::arg_str(args, 1).unwrap_or_default();
            let mut found = Vec::new();
            for (id, index, path) in data_files(rt.state) {
                if under(&id, &directory) && accepted(rt, &args[2], &id)? {
                    found.retain(|(known, _): &(Value, Value)| known.r().and_then(|obj| obj.as_mc()) != Some(Mc::Identifier(id.clone())));
                    found.push((value(Mc::Identifier(id)), resource(index, path)));
                }
            }
            Ok(Value::of(Obj::new(Kind::Map(found.into()))))
        },
        "listResourceStacks" => |rt, _, args| {
            let directory = crate::jdk::arg_str(args, 1).unwrap_or_default();
            let mut stacks: Vec<(String, Vec<Value>)> = Vec::new();
            for (id, index, path) in data_files(rt.state) {
                if under(&id, &directory) && accepted(rt, &args[2], &id)? {
                    match stacks.iter_mut().find(|(known, _)| *known == id) {
                        Some((_, stack)) => stack.push(resource(index, path)),
                        None => stacks.push((id, vec![resource(index, path)])),
                    }
                }
            }
            Ok(Value::of(Obj::new(Kind::Map(stacks.into_iter().map(|(id, stack)| (value(Mc::Identifier(id)), new_list(stack))).collect::<Vec<_>>().into()))))
        },
        "listPacks" => |_, _, _| Ok(Value::of(Obj::new(Kind::Stream(Vec::new())))),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}
