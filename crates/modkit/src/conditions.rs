//! Fabric API's resource conditions (`fabric:load_conditions`) that mods register themselves: a type
//! (`ResourceConditionType.create(id, codec)`) handed to `ResourceConditions.register`. A data file naming one is
//! decided as on Fabric: its codec reads the condition from the file's JSON (through `JsonOps`, with the mod's own
//! converted code), then the condition's `test` says whether the file loads.

use crate::class::JResult;
use crate::jdk::{Native, new_list, string};
use crate::rt::{Call, ModState, Rt};
use crate::value::{Kind, Value};

/// A condition type a mod registered.
pub struct ConditionType {
    pub id: String,
    pub codec: Value,
    pub mod_index: usize,
}

const TYPE: &str = "net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType";

/// The id and codec a type was made with (`create` keeps them as a two-item list).
fn parts(rt: &Rt<'_>, made: &Value) -> JResult<(Value, Value)> {
    let obj = made.r().ok_or_else(|| rt.null_pointer())?;
    let borrowed = obj.borrow();
    match &*borrowed {
        Kind::List(items) if items.len() == 2 => Ok((items[0].clone(), items[1].clone())),
        _ => Err(rt.unsupported("a resource condition type not made by ResourceConditionType.create")),
    }
}

pub fn method(owner: &str, name: &str, _descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        (TYPE, "create") => |_, _, args| Ok(new_list(args.to_vec())),
        (TYPE, "id") => |rt, _, args| Ok(parts(rt, &args[0])?.0),
        (TYPE, "codec") => |rt, _, args| Ok(parts(rt, &args[0])?.1),
        ("net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions", "register") => |rt, _, args| {
            let (id, codec) = parts(rt, &args[0])?;
            let id = id.r().map(|obj| crate::jdk::text_of(rt, &obj)).unwrap_or_default();
            let mod_index = rt.state.current;
            rt.state.resource_conditions.retain(|known| known.id != id);
            rt.state.resource_conditions.push(ConditionType { id, codec, mod_index });
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

/// Whether a condition of a registered type holds, given the condition's JSON object (with its `condition` key).
/// `None` when no mod registered that type; an error when the mod's code could not read or test it.
pub fn test(state: &mut ModState, host: &mut dyn crate::Host, id: &str, json: &str) -> Option<Result<bool, String>> {
    let (codec, mod_index) = state.resource_conditions.iter().find(|known| known.id == id).map(|known| (known.codec.clone(), known.mod_index))?;
    state.current = mod_index;
    let mut rt = Rt::new(state, host);
    let result = decide(&mut rt, codec, json);
    Some(result.map_err(|thrown| rt.describe(&thrown)))
}

fn decide(rt: &mut Rt<'_>, codec: Value, json: &str) -> JResult<bool> {
    let element = rt.invoke(Call::Static, "com/google/gson/JsonParser", "parseString", "(Ljava/lang/String;)Lcom/google/gson/JsonElement;", &[string(json)])?;
    let ops = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?;
    let codec = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "codec", "()Lcom/mojang/serialization/Codec;", &[codec])?;
    let parsed = rt.invoke(Call::Interface, "com/mojang/serialization/Decoder", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[codec, ops, element])?;
    let found = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[parsed])?;
    let condition = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[found, Value::null()])?;
    if condition.r().is_none() {
        return Err(rt.unsupported("a condition its codec could not read"));
    }
    let held = rt.invoke(Call::Interface, "net/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition", "test", "(Lnet/minecraft/resources/RegistryOps$RegistryInfoLookup;)Z", &[condition, Value::null()])?;
    Ok(matches!(held, Value::I(value) if value != 0))
}
