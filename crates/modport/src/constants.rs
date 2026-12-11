//! Constants of the vanilla classes Calcite answers itself instead of converting.
//!
//! Converted code reads static fields of those classes (`Avatar.DEFAULT_VEHICLE_ATTACHMENT`, `TreeFeatures.OAK`,
//! `ChunkPyramid.MAX_CHUNK_COORDINATE_VALUE`). Their static initializers never run, so the bridge could only hand
//! out a named stand-in. Here the initializers are evaluated at conversion time, for the values that are plain
//! data: numbers computed from other constants, vectors, identifiers and resource keys, including those built
//! through small helper methods such as `FeatureUtils.createKey("oak")`. The results go into the vanilla library
//! as a resource the runtime reads.
//!
//! The evaluation is conservative: an instruction it does not model forgets everything on the stack, values are
//! forgotten where control flow merges, and a field assigned more than once is left out. A value is only ever
//! missing, never wrong.

use std::collections::{HashMap, HashSet};

use crate::bytecode::K;
use crate::bytecode::{self, Arith, Invoke, Op};
use crate::classfile::{ClassFile, Constant};

/// Where the runtime finds the constants among the vanilla library's resources.
pub const RESOURCE: &str = "calcite/native-constants.txt";

const VEC3: &str = "net/minecraft/world/phys/Vec3";
const IDENTIFIER: &str = "net/minecraft/resources/Identifier";
const RESOURCE_KEY: &str = "net/minecraft/resources/ResourceKey";
const STATIC: u16 = 0x0008;
const FINAL: u16 = 0x0010;
/// How deep helper methods are followed.
const DEPTH: u32 = 4;

#[derive(Clone, Debug, PartialEq)]
enum V {
    Unknown,
    /// An `int`, `long`, `short`, `byte`, `char` or `boolean`.
    Int(i64),
    /// A `float` or `double`.
    Num(f64),
    Str(String),
    /// A `new` whose constructor has not run yet.
    New(String),
    Vec3([f64; 3]),
    Id(String),
    /// A resource key: its identifier and its registry's (empty where it was not folded).
    Key(String, String),
}

struct Folder<'a> {
    classes: HashMap<&'a str, &'a ClassFile>,
    /// Each class's evaluated static finals, once its initializer has been evaluated.
    statics: HashMap<&'a str, HashMap<String, V>>,
    running: HashSet<&'a str>,
}

/// The resource text for the static finals of `natives` that hold plain data: one line per field, tab-separated:
/// class, field, then `V x y z`, `I identifier`, `K identifier` (a resource key, by the identifier it names),
/// `N integer` or `D number`.
/// `others` are the jar's other classes, whose helpers and constants the initializers may use.
pub fn fold(natives: &[ClassFile], others: &[ClassFile]) -> String {
    let classes = natives.iter().chain(others).map(|class| (class.name.as_str(), class)).collect();
    let mut folder = Folder { classes, statics: HashMap::new(), running: HashSet::new() };
    let mut out = String::new();
    for class in natives {
        folder.evaluate_class(&class.name);
        let Some(values) = folder.statics.get(class.name.as_str()) else {
            continue;
        };
        let mut fields: Vec<(&String, &V)> = values.iter().collect();
        fields.sort_by(|a, b| a.0.cmp(b.0));
        for (field, value) in fields {
            let text = match value {
                V::Vec3([x, y, z]) => format!("V\t{x:?}\t{y:?}\t{z:?}"),
                V::Id(id) => format!("I\t{id}"),
                V::Key(id, registry) => format!("K\t{id}\t{registry}"),
                V::Int(number) => format!("N\t{number}"),
                V::Num(number) => format!("D\t{number:?}"),
                _ => continue,
            };
            out.push_str(&format!("{}\t{field}\t{text}\n", class.name));
        }
    }
    out
}

/// A value as the given kind holds it: an `int` wraps to 32 bits.
fn wrap(kind: K, number: i64) -> V {
    match kind {
        K::I => V::Int(i64::from(number as i32)),
        K::J => V::Int(number),
        _ => V::Unknown,
    }
}

fn convert(value: V, to: K) -> V {
    match (value, to) {
        (V::Int(number), K::I | K::J) => wrap(to, number),
        (V::Int(number), K::F) => V::Num(f64::from(number as f32)),
        (V::Int(number), K::D) => V::Num(number as f64),
        // Java's float-to-integer conversions saturate, as Rust's `as` does.
        (V::Num(number), K::I) => V::Int(i64::from(number as i32)),
        (V::Num(number), K::J) => V::Int(number as i64),
        (V::Num(number), K::F) => V::Num(f64::from(number as f32)),
        (V::Num(number), K::D) => V::Num(number),
        _ => V::Unknown,
    }
}

fn arithmetic(kind: K, arith: Arith, left: V, right: V) -> V {
    match (left, right) {
        (V::Int(a), V::Int(b)) => {
            let (a, b) = if kind == K::I { (i64::from(a as i32), i64::from(b as i32)) } else { (a, b) };
            let bits = if kind == K::I { 31 } else { 63 };
            let result = match arith {
                Arith::Add => a.wrapping_add(b),
                Arith::Sub => a.wrapping_sub(b),
                Arith::Mul => a.wrapping_mul(b),
                Arith::Div | Arith::Rem if b == 0 => return V::Unknown,
                Arith::Div if kind == K::I => i64::from((a as i32).wrapping_div(b as i32)),
                Arith::Rem if kind == K::I => i64::from((a as i32).wrapping_rem(b as i32)),
                Arith::Div => a.wrapping_div(b),
                Arith::Rem => a.wrapping_rem(b),
                Arith::Shl if kind == K::I => i64::from((a as i32).wrapping_shl((b & bits) as u32)),
                Arith::Shr if kind == K::I => i64::from((a as i32).wrapping_shr((b & bits) as u32)),
                Arith::Ushr if kind == K::I => i64::from(((a as i32 as u32).wrapping_shr((b & bits) as u32)) as i32),
                Arith::Shl => a.wrapping_shl((b & bits) as u32),
                Arith::Shr => a.wrapping_shr((b & bits) as u32),
                Arith::Ushr => (a as u64).wrapping_shr((b & bits) as u32) as i64,
                Arith::And => a & b,
                Arith::Or => a | b,
                Arith::Xor => a ^ b,
            };
            wrap(kind, result)
        }
        (V::Num(a), V::Num(b)) => {
            let result = match arith {
                Arith::Add => a + b,
                Arith::Sub => a - b,
                Arith::Mul => a * b,
                Arith::Div => a / b,
                Arith::Rem => a % b,
                _ => return V::Unknown,
            };
            V::Num(if kind == K::F { f64::from(result as f32) } else { result })
        }
        _ => V::Unknown,
    }
}

fn identifier(text: &str) -> String {
    if text.contains(':') { text.to_owned() } else { format!("minecraft:{text}") }
}

impl<'a> Folder<'a> {
    fn evaluate_class(&mut self, name: &str) {
        let Some(&class) = self.classes.get(name) else {
            return;
        };
        if self.statics.contains_key(class.name.as_str()) || !self.running.insert(class.name.as_str()) {
            return;
        }
        let mut puts: HashMap<String, V> = HashMap::new();
        let mut assigned: HashSet<String> = HashSet::new();
        if let Some(init) = class.methods.iter().find(|method| method.name == "<clinit>") {
            self.run(class, init, Vec::new(), 0, Some((&mut puts, &mut assigned)));
        }
        let finals: HashSet<&str> = class.fields.iter().filter(|field| field.access & (STATIC | FINAL) == STATIC | FINAL).map(|field| field.name.as_str()).collect();
        puts.retain(|field, value| finals.contains(field.as_str()) && matches!(value, V::Vec3(_) | V::Id(_) | V::Key(..) | V::Int(_) | V::Num(_)));
        self.running.remove(class.name.as_str());
        self.statics.insert(class.name.as_str(), puts);
    }

    fn get_static(&mut self, owner: &str, name: &str) -> V {
        self.evaluate_class(owner);
        self.statics.get(owner).and_then(|values| values.get(name)).cloned().unwrap_or(V::Unknown)
    }

    /// Runs `method` symbolically. With `puts`, it is the class's static initializer and its assignments to its own
    /// static fields are collected; a field assigned twice (on two branches, say) is dropped.
    fn run(&mut self, class: &'a ClassFile, method: &crate::classfile::Member, args: Vec<V>, depth: u32, mut puts: Option<(&mut HashMap<String, V>, &mut HashSet<String>)>) -> V {
        let Some(code) = &method.code else {
            return V::Unknown;
        };
        let Ok(insns) = bytecode::decode(&code.bytes, class) else {
            return V::Unknown;
        };
        let mut merges: HashSet<u32> = insns.iter().flat_map(|insn| insn.op.targets()).collect();
        merges.extend(code.handlers.iter().map(|handler| handler.handler));
        let mut locals: Vec<V> = vec![V::Unknown; usize::from(code.max_locals).max(1)];
        let mut slot = usize::from(method.access & STATIC == 0);
        for (arg, kind) in args.into_iter().zip(crate::analyze::parameters(&method.descriptor)) {
            if let Some(local) = locals.get_mut(slot) {
                *local = arg;
            }
            slot += if kind.wide() { 2 } else { 1 };
        }
        let mut stack: Vec<V> = Vec::new();
        let pop = |stack: &mut Vec<V>| stack.pop().unwrap_or(V::Unknown);
        for insn in &insns {
            if merges.contains(&insn.pc) {
                stack.clear();
            }
            match &insn.op {
                Op::Nop | Op::CheckCast(_) => {}
                Op::Int(value) => stack.push(V::Int(i64::from(*value))),
                Op::Long(value) => stack.push(V::Int(*value)),
                Op::Float(value) => stack.push(V::Num(f64::from(*value))),
                Op::Double(value) => stack.push(V::Num(*value)),
                Op::Ldc(constant) => stack.push(match constant {
                    Constant::Int(value) => V::Int(i64::from(*value)),
                    Constant::Float(value) => V::Num(f64::from(*value)),
                    Constant::Long(value) => V::Int(*value),
                    Constant::Double(value) => V::Num(*value),
                    Constant::Str(text) => V::Str(text.clone()),
                    _ => V::Unknown,
                }),
                Op::Load(_, index) => stack.push(locals.get(usize::from(*index)).cloned().unwrap_or(V::Unknown)),
                Op::Store(_, index) => {
                    let value = pop(&mut stack);
                    if let Some(local) = locals.get_mut(usize::from(*index)) {
                        *local = value;
                    }
                }
                Op::Dup => {
                    let top = stack.last().cloned().unwrap_or(V::Unknown);
                    stack.push(top);
                }
                Op::Pop => {
                    pop(&mut stack);
                }
                Op::Convert(_, to) => {
                    let value = pop(&mut stack);
                    stack.push(convert(value, *to));
                }
                Op::Neg(kind) => {
                    let value = pop(&mut stack);
                    stack.push(match value {
                        V::Int(number) => wrap(*kind, number.wrapping_neg()),
                        V::Num(number) => V::Num(-number),
                        _ => V::Unknown,
                    });
                }
                Op::Arith(kind, arith) => {
                    let right = pop(&mut stack);
                    let left = pop(&mut stack);
                    stack.push(arithmetic(*kind, *arith, left, right));
                }
                Op::New(created) => stack.push(V::New(created.clone())),
                Op::GetStatic(member) => {
                    let value = if member.owner == class.name && puts.is_some() {
                        // The class's own constant, read later in its own initializer.
                        puts.as_ref().and_then(|(values, _)| values.get(&member.name).cloned()).unwrap_or(V::Unknown)
                    } else {
                        self.get_static(&member.owner, &member.name)
                    };
                    stack.push(value);
                }
                Op::PutStatic(member) => {
                    let value = pop(&mut stack);
                    if member.owner == class.name
                        && let Some((values, assigned)) = puts.as_mut()
                    {
                        if assigned.insert(member.name.clone()) {
                            values.insert(member.name.clone(), value);
                        } else {
                            values.insert(member.name.clone(), V::Unknown);
                        }
                    }
                }
                Op::Invoke(kind, member) => {
                    let count = crate::analyze::parameters(&member.descriptor).len();
                    let at = stack.len().saturating_sub(count);
                    let mut args: Vec<V> = stack.split_off(at);
                    while args.len() < count {
                        args.insert(0, V::Unknown);
                    }
                    let returns = crate::analyze::returns(&member.descriptor).is_some();
                    match kind {
                        Invoke::Special if member.name == "<init>" => {
                            pop(&mut stack);
                            let built = match (member.owner.as_str(), member.descriptor.as_str(), args.as_slice()) {
                                (VEC3, "(DDD)V", [V::Num(x), V::Num(y), V::Num(z)]) => V::Vec3([*x, *y, *z]),
                                _ => V::Unknown,
                            };
                            if stack.last() == Some(&V::New(member.owner.clone())) {
                                stack.pop();
                                stack.push(built);
                            }
                        }
                        Invoke::Static => {
                            let result = self.call_static(&member.owner, &member.name, &member.descriptor, args, depth);
                            if returns {
                                stack.push(result);
                            }
                        }
                        _ => {
                            pop(&mut stack);
                            if returns {
                                stack.push(V::Unknown);
                            }
                        }
                    }
                }
                Op::Return(Some(_)) => return pop(&mut stack),
                Op::Return(None) => return V::Unknown,
                _ => stack.clear(),
            }
        }
        V::Unknown
    }

    fn call_static(&mut self, owner: &str, name: &str, descriptor: &str, args: Vec<V>, depth: u32) -> V {
        match (owner, name, args.as_slice()) {
            (IDENTIFIER, "withDefaultNamespace", [V::Str(path)]) => return V::Id(format!("minecraft:{path}")),
            (IDENTIFIER, "fromNamespaceAndPath", [V::Str(namespace), V::Str(path)]) => return V::Id(format!("{namespace}:{path}")),
            (IDENTIFIER, "parse", [V::Str(text)]) => return V::Id(identifier(text)),
            (RESOURCE_KEY, "create", [registry, V::Id(id)]) => {
                let registry = match registry {
                    V::Key(registry, _) => registry.clone(),
                    _ => String::new(),
                };
                return V::Key(id.clone(), registry);
            }
            (RESOURCE_KEY, "createRegistryKey", [V::Id(id)]) => return V::Key(id.clone(), "minecraft:root".to_owned()),
            (IDENTIFIER | RESOURCE_KEY, ..) => return V::Unknown,
            _ => {}
        }
        if depth >= DEPTH {
            return V::Unknown;
        }
        let Some(&class) = self.classes.get(owner) else {
            return V::Unknown;
        };
        let Some(method) = class.methods.iter().find(|method| method.name == name && method.descriptor == descriptor && method.access & STATIC != 0) else {
            return V::Unknown;
        };
        self.run(class, method, args, depth + 1, None)
    }
}

#[cfg(test)]
mod tests {
    use super::{V, arithmetic, identifier};
    use crate::bytecode::K;
    use crate::bytecode::Arith;

    #[test]
    fn identifiers_default_to_minecraft() {
        assert_eq!(identifier("oak"), "minecraft:oak");
        assert_eq!(identifier("mod:thing"), "mod:thing");
    }

    #[test]
    fn arithmetic_follows_java() {
        assert_eq!(arithmetic(K::I, Arith::Add, V::Int(i64::from(i32::MAX)), V::Int(1)), V::Int(i64::from(i32::MIN)));
        assert_eq!(arithmetic(K::I, Arith::Shr, V::Int(29_999_999), V::Int(4)), V::Int(1_874_999));
        assert_eq!(arithmetic(K::I, Arith::Ushr, V::Int(-1), V::Int(28)), V::Int(15));
        assert_eq!(arithmetic(K::I, Arith::Div, V::Int(-7), V::Int(2)), V::Int(-3));
        assert_eq!(arithmetic(K::J, Arith::Shl, V::Int(1), V::Int(40)), V::Int(1 << 40));
        assert_eq!(arithmetic(K::I, Arith::Div, V::Int(1), V::Int(0)), V::Unknown);
    }
}
