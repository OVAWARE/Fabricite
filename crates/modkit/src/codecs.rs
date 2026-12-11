//! The game's codecs that mods use as building blocks (`Identifier.CODEC`, `ComponentSerialization.CODEC`,
//! `UUIDUtil.CODEC`, `BlockPos.CODEC`, ...), over any `DynamicOps`.
//!
//! DataFixerUpper itself is converted with the mods, so `fieldOf`, `listOf`, `RecordCodecBuilder` and the like are
//! its own code: only `encode` and `decode` of these leaf codecs are native. A value goes to JSON first, then is
//! built with the ops the mod passed (`NbtOps`, `JsonOps`, ...); decoding converts the input to JSON with the ops'
//! own `convertTo`.

use serde_json::Value as Json;

use crate::class::JResult;
use crate::host::Text;
use crate::jdk::{Native, string};
use crate::mc::{self, Mc};
use crate::rt::{Call, Rt};
use crate::value::{Kind, Obj, Value};

const OPS: &str = "com/mojang/serialization/DynamicOps";

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Component,
    Style,
    Identifier,
    ResourceKey,
    /// UUIDs as four ints (`UUIDUtil.CODEC`).
    UuidInts,
    /// UUIDs as text (`UUIDUtil.STRING_CODEC`, and the lenient codec when encoding).
    UuidString,
    BlockPos,
    Vec3,
}

fn shape(name: &str) -> Option<Shape> {
    Some(match name {
        "component" => Shape::Component,
        "style" => Shape::Style,
        "ResourceKey.codec" => Shape::ResourceKey,
        "net/minecraft/resources/Identifier.CODEC" => Shape::Identifier,
        "net/minecraft/core/UUIDUtil.CODEC" => Shape::UuidInts,
        "net/minecraft/core/UUIDUtil.STRING_CODEC" | "net/minecraft/core/UUIDUtil.LENIENT_CODEC" | "net/minecraft/core/UUIDUtil.AUTHLIB_CODEC" => Shape::UuidString,
        "net/minecraft/core/BlockPos.CODEC" => Shape::BlockPos,
        "net/minecraft/world/phys/Vec3.CODEC" => Shape::Vec3,
        _ => return None,
    })
}

fn codec_shape(rt: &Rt<'_>, codec: &Value) -> JResult<Shape> {
    let name = match codec.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::Codec(name)) => name,
        _ => return Err(rt.unsupported("this codec")),
    };
    shape(name).ok_or_else(|| rt.unsupported(&format!("the codec {}", name.replace('/', "."))))
}

fn uuid_ints(id: u128) -> [i32; 4] {
    [(id >> 96) as i32, (id >> 64) as i32, (id >> 32) as i32, id as i32]
}

/// A Java value as the JSON its codec writes.
fn to_json(rt: &mut Rt<'_>, shape: Shape, value: &Value) -> JResult<Option<Json>> {
    let handle = value.r().and_then(|obj| obj.as_mc());
    Ok(match shape {
        Shape::Component => serde_json::from_str(&crate::text::text_of(rt, value).json()).ok(),
        Shape::Style => {
            let style = crate::text::style_of(rt, value)?;
            let json: Option<Json> = serde_json::from_str(&Text { style, ..Text::default() }.json()).ok();
            json.map(|mut json| {
                if let Some(object) = json.as_object_mut() {
                    object.remove("text");
                }
                json
            })
        }
        Shape::Identifier | Shape::ResourceKey => match handle {
            Some(Mc::Identifier(id) | Mc::ResourceKey(id, _) | Mc::Item(id) | Mc::Block(id)) => Some(Json::String(id)),
            _ => value.r().map(|obj| Json::String(crate::jdk::text_of(rt, &obj))),
        },
        Shape::UuidInts | Shape::UuidString => {
            let id = match value.r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Uuid(id) => Some(*id),
                    _ => None,
                },
                None => None,
            };
            id.map(|id| if shape == Shape::UuidInts { Json::from(uuid_ints(id).to_vec()) } else { Json::String(crate::jdk::uuid_text(id)) })
        }
        Shape::BlockPos => match handle {
            Some(Mc::BlockPos(position)) => Some(Json::from(position.to_vec())),
            _ => None,
        },
        Shape::Vec3 => match handle {
            Some(Mc::Vec3(position)) => Some(Json::from(position.to_vec())),
            _ => None,
        },
    })
}

/// The JSON a codec reads, as the Java value it decodes to.
fn from_json(shape: Shape, json: &Json) -> Option<Value> {
    let ints = |count: usize| -> Option<Vec<i64>> {
        let items = json.as_array()?;
        (items.len() == count).then(|| items.iter().map(Json::as_i64).collect::<Option<Vec<_>>>())?
    };
    Some(match shape {
        Shape::Component => crate::text::component(Text::from_json(json)?),
        Shape::Style => crate::text::style_value(Text::from_json(json).filter(|_| json.is_object())?.style),
        Shape::Identifier => {
            let id = json.as_str()?;
            mc::value(Mc::Identifier(if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") }))
        }
        Shape::ResourceKey => {
            let id = json.as_str()?;
            mc::value(Mc::ResourceKey(if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") }, String::new()))
        }
        Shape::UuidInts => {
            let parts = ints(4)?;
            let id = parts.iter().fold(0u128, |id, part| id << 32 | u128::from(*part as i32 as u32));
            Value::of(Obj::new(Kind::Uuid(id)))
        }
        Shape::UuidString => {
            let text = json.as_str()?;
            Value::of(Obj::new(Kind::Uuid(crate::jdk::parse_uuid(text)?)))
        }
        Shape::BlockPos => {
            let parts = ints(3)?;
            mc::value(Mc::BlockPos([parts[0] as i32, parts[1] as i32, parts[2] as i32]))
        }
        Shape::Vec3 => {
            let items = json.as_array().filter(|items| items.len() == 3)?;
            let parts: Vec<f64> = items.iter().map(Json::as_f64).collect::<Option<_>>()?;
            mc::value(Mc::Vec3([parts[0], parts[1], parts[2]]))
        }
    })
}

fn ops_call(rt: &mut Rt<'_>, ops: &Value, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let mut full = vec![ops.clone()];
    full.extend_from_slice(args);
    rt.invoke(Call::Interface, OPS, name, descriptor, &full)
}

/// JSON as a value of the mod's ops. Lists of whole numbers that are a UUID or a position become int lists, as the
/// game's codecs write them.
fn build(rt: &mut Rt<'_>, ops: &Value, json: &Json, int_list: bool) -> JResult<Value> {
    match json {
        Json::Null => ops_call(rt, ops, "empty", "()Ljava/lang/Object;", &[]),
        Json::Bool(flag) => ops_call(rt, ops, "createBoolean", "(Z)Ljava/lang/Object;", &[Value::I(i32::from(*flag))]),
        Json::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) if i32::try_from(whole).is_ok() => ops_call(rt, ops, "createInt", "(I)Ljava/lang/Object;", &[Value::I(whole as i32)]),
            (Some(whole), _) => ops_call(rt, ops, "createLong", "(J)Ljava/lang/Object;", &[Value::J(whole)]),
            (_, Some(real)) => ops_call(rt, ops, "createDouble", "(D)Ljava/lang/Object;", &[Value::D(real)]),
            _ => ops_call(rt, ops, "empty", "()Ljava/lang/Object;", &[]),
        },
        Json::String(text) => ops_call(rt, ops, "createString", "(Ljava/lang/String;)Ljava/lang/Object;", &[string(text)]),
        Json::Array(items) if int_list && items.iter().all(|item| item.as_i64().is_some()) => {
            let ints = items.iter().map(|item| Value::I(item.as_i64().unwrap_or_default() as i32)).collect();
            let stream = Value::of(Obj::new(Kind::Stream(ints)));
            ops_call(rt, ops, "createIntList", "(Ljava/util/stream/IntStream;)Ljava/lang/Object;", &[stream])
        }
        Json::Array(items) => {
            let mut built = Vec::with_capacity(items.len());
            for item in items {
                built.push(build(rt, ops, item, false)?);
            }
            let stream = Value::of(Obj::new(Kind::Stream(built)));
            ops_call(rt, ops, "createList", "(Ljava/util/stream/Stream;)Ljava/lang/Object;", &[stream])
        }
        Json::Object(fields) => {
            let mut entries = Vec::with_capacity(fields.len());
            for (key, value) in fields {
                let key = ops_call(rt, ops, "createString", "(Ljava/lang/String;)Ljava/lang/Object;", &[string(key)])?;
                entries.push((key, build(rt, ops, value, false)?));
            }
            let map = Value::of(Obj::new(Kind::Map(entries.into())));
            ops_call(rt, ops, "createMap", "(Ljava/util/Map;)Ljava/lang/Object;", &[map])
        }
    }
}

/// A value of the mod's ops as JSON, through the ops' own conversion to `JsonOps`.
fn read(rt: &mut Rt<'_>, ops: &Value, input: &Value) -> JResult<Option<Json>> {
    let json_ops = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?;
    let is_json = ops.r().zip(json_ops.r()).is_some_and(|(ops, json_ops)| ops.same(&json_ops));
    let element = if is_json { input.clone() } else { ops_call(rt, ops, "convertTo", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", &[json_ops, input.clone()])? };
    let Some(element) = element.r() else { return Ok(None) };
    let text = rt.to_string(&element)?;
    Ok(serde_json::from_str(&text).ok())
}

/// `Encoder.encode(input, ops, prefix)`.
fn encode(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
    let shape = codec_shape(rt, &args[0])?;
    let (input, ops, prefix) = (&args[1], &args[2], &args[3]);
    let Some(json) = to_json(rt, shape, input)? else {
        return crate::text::data_result(rt, None, "Not a value this codec can encode");
    };
    let built = build(rt, ops, &json, matches!(shape, Shape::UuidInts | Shape::BlockPos))?;
    ops_call(rt, ops, "mergeToPrimitive", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[prefix.clone(), built])
}

/// `Decoder.decode(ops, input)`: a pair of the value and what is left of the input (nothing).
fn decode(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
    let shape = codec_shape(rt, &args[0])?;
    let (ops, input) = (&args[1], &args[2]);
    let decoded = read(rt, ops, input)?.and_then(|json| from_json(shape, &json));
    let Some(decoded) = decoded else {
        let shown = match input.r() {
            Some(obj) => rt.to_string(&obj)?,
            None => "null".to_owned(),
        };
        return crate::text::data_result(rt, None, &format!("Not a valid value for this codec: {shown}"));
    };
    let rest = ops_call(rt, ops, "empty", "()Ljava/lang/Object;", &[])?;
    let pair = rt.invoke(Call::Static, "com/mojang/datafixers/util/Pair", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", &[decoded, rest])?;
    crate::text::data_result(rt, Some(pair), "")
}

pub fn method(owner: &str, name: &str) -> Option<Native> {
    if !matches!(owner, "com/mojang/serialization/Codec" | "com/mojang/serialization/Encoder" | "com/mojang/serialization/Decoder") {
        return None;
    }
    let native: Native = match name {
        "encode" => |rt, _, args| encode(rt, args),
        "decode" => |rt, _, args| decode(rt, args),
        _ => return None,
    };
    Some(native)
}
