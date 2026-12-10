//! Mixins at run time.
//!
//! Mixins into the classes of converted mods are woven in by calcite-modport while it translates the target, exactly where
//! the Mixin library would put them. Mixins into Minecraft's own classes run here: Calcite calls [`site`] at the places in
//! its Rust code that do what a vanilla method does, named by that method, and every injector aimed at it runs.

use crate::class::{ClassInfo, JResult, MethodFn};
use crate::host::Host;
use crate::mc::{self, Mc};
use crate::rt::{Call, ModState, Rt, Thrown};
use crate::value::{Kind, Obj, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectorKind {
    Inject,
    ModifyArg,
    ModifyArgs,
    ModifyVariable,
    ModifyReturnValue,
    ModifyConstant,
    ModifyExpressionValue,
    Redirect,
    WrapOperation,
    WrapWithCondition,
    WrapMethod,
    Overwrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Head,
    Return,
    Tail,
    Invoke,
    Field,
    Constant,
    New,
    Load,
    Store,
    JumpOrOther,
}

pub struct At {
    pub point: Point,
    /// What an `INVOKE`, `FIELD` or `NEW` point aims at, such as `Lnet/minecraft/world/entity/Entity;discard()V`.
    pub target: &'static str,
    pub ordinal: i32,
    /// `Shift.BEFORE` (-1), none (0) or `Shift.AFTER` (1).
    pub shift: i8,
}

pub struct Injector {
    pub kind: InjectorKind,
    /// The target method as written in the annotation: `tick`, `tick()V` or `Lnet/minecraft/Foo;tick()V`.
    pub method: &'static str,
    pub at: At,
    pub handler: MethodFn,
    pub handler_name: &'static str,
    pub handler_descriptor: &'static str,
    pub handler_static: bool,
    pub cancellable: bool,
    /// The argument index of `@ModifyArg`, or the local index of `@ModifyVariable` (-1 when chosen by type).
    pub index: i32,
    pub priority: i32,
}

pub enum Accessor {
    Get(&'static str),
    Set(&'static str),
    Invoke(&'static str),
}

/// A mixin class aimed at classes outside the converted mods.
pub struct MixinDef {
    pub class: &'static ClassInfo,
    pub targets: &'static [&'static str],
    pub injectors: &'static [Injector],
    /// Methods of an `@Accessor` or `@Invoker` interface: (name, descriptor, what it reaches).
    pub accessors: &'static [(&'static str, &'static str, Accessor)],
    pub priority: i32,
}

impl Injector {
    /// Whether the injector aims at the given method of its target class.
    pub fn aims_at(&self, name: &str, descriptor: &str) -> bool {
        let selector = self.method.rsplit(';').next().unwrap_or(self.method);
        let selector = if self.method.contains(';') && self.method.starts_with('L') {
            // `Lowner;name(desc)`: the part after the owner.
            &self.method[self.method.find(';').map_or(0, |at| at + 1)..]
        } else {
            selector
        };
        let selector = selector.trim();
        if selector == "*" || selector == "<init>*" && name == "<init>" {
            return true;
        }
        match selector.find('(') {
            Some(at) => &selector[..at] == name && &selector[at..] == descriptor,
            None => selector.trim_end_matches('*') == name || (selector.ends_with('*') && name.starts_with(selector.trim_end_matches('*'))),
        }
    }
}

/// What injectors decided at a site.
#[derive(Default)]
pub struct Outcome {
    pub cancelled: bool,
    /// Set by `setReturnValue`, or a value `@ModifyReturnValue` produced.
    pub returned: Option<Value>,
    pub errors: Vec<String>,
}

pub fn callback(cancellable: bool, returnable: bool, value: Option<Value>) -> Obj {
    Obj::mc(Mc::Callback { cancellable, cancelled: false, value: if returnable { Some(Box::new(value.unwrap_or_default())) } else { None } })
}

pub fn callback_state(callback: &Obj) -> (bool, Option<Value>) {
    match callback.as_mc() {
        Some(Mc::Callback { cancelled, value, .. }) => (cancelled, value.map(|value| *value)),
        _ => (false, None),
    }
}

pub fn callback_method(name: &str) -> Option<crate::jdk::Native> {
    let native: crate::jdk::Native = match name {
        "cancel" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let refused = match &mut *obj.borrow_mut() {
                Kind::Mc(Mc::Callback { cancellable, cancelled, .. }) => {
                    if *cancellable {
                        *cancelled = true;
                        false
                    } else {
                        true
                    }
                }
                _ => false,
            };
            if refused {
                return Err(rt.throwable("org/spongepowered/asm/mixin/injection/callback/CancellationException", Some("The callback is not cancellable".to_owned())));
            }
            Ok(Value::Void)
        },
        "isCancelled" => |rt, _, args| Ok(crate::jdk::boolean(callback_state(&args[0].r().ok_or_else(|| rt.null_pointer())?).0)),
        "isCancellable" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            Ok(crate::jdk::boolean(matches!(obj.as_mc(), Some(Mc::Callback { cancellable: true, .. }))))
        },
        "setReturnValue" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let refused = match &mut *obj.borrow_mut() {
                Kind::Mc(Mc::Callback { cancellable, cancelled, value, .. }) => {
                    if *cancellable {
                        *cancelled = true;
                        *value = Some(Box::new(args[1].clone()));
                        false
                    } else {
                        true
                    }
                }
                _ => false,
            };
            if refused {
                return Err(rt.throwable("org/spongepowered/asm/mixin/injection/callback/CancellationException", Some("The callback is not cancellable".to_owned())));
            }
            Ok(Value::Void)
        },
        "getReturnValue" | "getReturnValueZ" | "getReturnValueB" | "getReturnValueC" | "getReturnValueS" | "getReturnValueI" | "getReturnValueJ" | "getReturnValueF" | "getReturnValueD" => |rt, descriptor, args| {
            let value = callback_state(&args[0].r().ok_or_else(|| rt.null_pointer())?).1.unwrap_or_default();
            Ok(crate::rt::conform(crate::descriptor::return_type(descriptor).as_bytes()[0], &value))
        },
        "getId" => |_, _, _| Ok(crate::jdk::string("mixin")),
        _ => return None,
    };
    Some(native)
}

/// `Operation.call(...)` of `@WrapOperation`: runs the wrapped call with the arguments the handler passes on.
pub fn call_operation(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
    let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
    let Some(Mc::Operation { owner, name, descriptor, call }) = obj.as_mc() else {
        return Err(rt.null_pointer());
    };
    let passed: Vec<Value> = match args.get(1).and_then(Value::r) {
        Some(array) => match &*array.borrow() {
            Kind::Array(items) => items.values(),
            _ => vec![Value::of(array.clone())],
        },
        None => Vec::new(),
    };
    let adapted = crate::rt::adapt_arguments(descriptor, call != Call::Static, &passed);
    let result = rt.invoke(call, owner, name, descriptor, &adapted)?;
    Ok(crate::rt::conform(b'L', &result))
}

/// A method a mixin added to a game class (or an accessor it declared), called on a handle of that class.
pub fn call_added(rt: &mut Rt<'_>, owner: &str, name: &'static str, descriptor: &'static str, args: &[Value]) -> Option<JResult<Value>> {
    let receiver = args.first().and_then(Value::r)?;
    let handle = receiver.as_mc()?;
    let target_class = handle.class();
    let mods = rt.state.mods.clone();
    for def in mods {
        for mixin in def.mixins {
            let aims = mixin.targets.iter().any(|target| *target == target_class || mc::family(target) == mc::family(target_class) && mc::family(target) != mc::Family::Other || *target == owner);
            let declared = mixin.class.name == owner || mixin.class.interfaces.contains(&owner);
            if !aims && !declared {
                continue;
            }
            if let Some((_, _, accessor)) = mixin.accessors.iter().find(|(method, method_descriptor, _)| *method == name && *method_descriptor == descriptor) {
                let target = mixin.targets.first().copied().unwrap_or(target_class);
                return Some(match accessor {
                    Accessor::Get(field) => mc::get_field(rt, target, field, crate::descriptor::return_type(descriptor), &receiver),
                    Accessor::Set(field) => mc::put_field(rt, target, field, &receiver, args.get(1).cloned().unwrap_or_default()).map(|()| Value::Void),
                    Accessor::Invoke(method) => {
                        let method: &'static str = method;
                        rt.invoke(Call::Virtual, target, method, descriptor, args)
                    }
                });
            }
            if let Some(code) = mixin.class.method(name, descriptor).and_then(|method| method.code) {
                return Some(rt.enter(code, args));
            }
        }
    }
    None
}

/// Runs the injectors aimed at a Minecraft method at one point of it.
///
/// `this` is the handle of the object the method runs on (`Value::Void` for static methods), `args` are its arguments,
/// which `@ModifyVariable` and `@ModifyArg` may replace, and `returned` is the value about to be returned at `RETURN`.
pub fn site(state: &mut ModState, host: &mut dyn Host, (class, method, descriptor): (&str, &str, &str), point: Point, this: &Value, args: &mut [Value], returned: Option<&Value>) -> Outcome {
    let mut outcome = Outcome::default();
    let returnable = !descriptor.ends_with(")V");
    let mut chosen: Vec<(usize, &'static Injector, bool)> = Vec::new();
    for (index, def) in state.mods.iter().enumerate() {
        for mixin in def.mixins {
            if !mixin.targets.contains(&class) {
                continue;
            }
            for injector in mixin.injectors {
                let at_point = match injector.at.point {
                    Point::Tail => point == Point::Tail || point == Point::Return,
                    other => other == point,
                };
                if at_point && injector.aims_at(method, descriptor) {
                    chosen.push((index, injector, returnable));
                }
            }
        }
    }
    chosen.sort_by_key(|(_, injector, _)| injector.priority);
    let mut current_return = returned.cloned();
    for (index, injector, returnable) in chosen {
        state.current = index;
        let mut rt = Rt::new(state, host);
        let ran = run_injector(&mut rt, injector, this, args, current_return.as_ref(), returnable);
        match ran {
            Ok(Some(Decision::Cancel(value))) => {
                outcome.cancelled = true;
                if value.is_some() {
                    outcome.returned = value;
                }
                break;
            }
            Ok(Some(Decision::Return(value))) => {
                current_return = Some(value.clone());
                outcome.returned = Some(value);
            }
            Ok(None) => {}
            Err(thrown) => {
                let text = rt.describe(&thrown);
                outcome.errors.push(format!("{} in {}: {text}", injector.handler_name, state_mod_name(state, index)));
            }
        }
    }
    outcome
}

fn state_mod_name(state: &ModState, index: usize) -> &'static str {
    state.mods.get(index).map_or("?", |def| def.id)
}

enum Decision {
    Cancel(Option<Value>),
    Return(Value),
}

fn run_injector(rt: &mut Rt<'_>, injector: &'static Injector, this: &Value, args: &mut [Value], returned: Option<&Value>, returnable: bool) -> JResult<Option<Decision>> {
    let mut call_args: Vec<Value> = Vec::new();
    if !injector.handler_static {
        call_args.push(this.clone());
    }
    let parameters = crate::descriptor::parameters(injector.handler_descriptor);
    match injector.kind {
        InjectorKind::Inject => {
            let info = callback(injector.cancellable, returnable, returned.cloned());
            // The handler takes the target's arguments (or none), then the callback, then any captured locals.
            let wanted = parameters.iter().position(|parameter| parameter.contains("CallbackInfo")).unwrap_or(parameters.len());
            for index in 0..wanted {
                call_args.push(args.get(index).cloned().unwrap_or_default());
            }
            call_args.push(Value::of(info.clone()));
            for _ in wanted + 1..parameters.len() {
                call_args.push(Value::null());
            }
            rt.enter(injector.handler, &call_args)?;
            let (cancelled, value) = callback_state(&info);
            Ok(cancelled.then_some(Decision::Cancel(if returnable { value } else { None })))
        }
        InjectorKind::ModifyVariable | InjectorKind::ModifyArg => {
            let slot = choose_argument(injector, &parameters, args);
            let Some(slot) = slot else {
                return Ok(None);
            };
            call_args.push(args[slot].clone());
            for index in 0..parameters.len().saturating_sub(1) {
                call_args.push(args.get(index).cloned().unwrap_or_default());
            }
            call_args.truncate(usize::from(!injector.handler_static) + parameters.len());
            let produced = rt.enter(injector.handler, &call_args)?;
            args[slot] = produced;
            Ok(None)
        }
        InjectorKind::ModifyReturnValue | InjectorKind::ModifyExpressionValue => {
            call_args.push(returned.cloned().unwrap_or_default());
            let produced = rt.enter(injector.handler, &call_args)?;
            Ok(Some(Decision::Return(produced)))
        }
        InjectorKind::Overwrite | InjectorKind::WrapMethod => {
            for arg in args.iter() {
                call_args.push(arg.clone());
            }
            let produced = rt.enter(injector.handler, &call_args)?;
            Ok(Some(Decision::Cancel(Some(produced))))
        }
        // Redirects and wraps replace a call inside the method body; at a site Calcite reports the call instead.
        _ => Ok(None),
    }
}

fn choose_argument(injector: &Injector, parameters: &[&str], args: &[Value]) -> Option<usize> {
    if injector.index >= 0 {
        let index = usize::try_from(injector.index).ok()?;
        return (index < args.len()).then_some(index);
    }
    // Chosen by type: the first argument whose kind matches the handler's first parameter.
    let wanted = parameters.first()?.as_bytes()[0];
    args.iter().position(|arg| match (wanted, arg) {
        (b'I' | b'Z' | b'B' | b'C' | b'S', Value::I(_)) | (b'J', Value::J(_)) | (b'F', Value::F(_)) | (b'D', Value::D(_)) | (b'L' | b'[', Value::R(_)) => true,
        _ => false,
    })
}

/// Errors a site produced, logged the way Mixin logs a failing handler.
pub fn report(outcome: &Outcome, log: impl Fn(&str)) {
    for error in &outcome.errors {
        log(&format!("Mixin handler failed: {error}"));
    }
}

/// Whether any converted mod aims an injector at this method; Calcite checks this before building site arguments.
pub fn wanted(state: &ModState, class: &str, method: &str, descriptor: &str) -> bool {
    state.mods.iter().any(|def| def.mixins.iter().any(|mixin| mixin.targets.contains(&class) && mixin.injectors.iter().any(|injector| injector.aims_at(method, descriptor))))
}

pub fn thrown_text(rt: &mut Rt<'_>, thrown: &Thrown) -> String {
    rt.describe(thrown)
}

/// A place in Calcite's Rust code that does what a vanilla method does, where mixins aimed at that method run.
pub struct Site {
    pub class: &'static str,
    pub method: &'static str,
    pub descriptor: &'static str,
    pub points: &'static [Point],
}

/// Every mixin site Calcite calls [`site`] from.
pub static SITES: &[Site] = &crate::sites::SITES;

/// Whether an injector aimed at `selector` of `class` at `point` has a site in Calcite.
pub fn bound(class: &str, selector: &str, point: Point) -> bool {
    SITES.iter().any(|site| {
        site.class == class
            && crate::mixin::selector_matches(selector, site.method, site.descriptor)
            && site.points.iter().any(|offered| *offered == point || (*offered == Point::Return && point == Point::Tail) || (*offered == Point::Tail && point == Point::Return))
    })
}

pub fn selector_matches(selector: &str, name: &str, descriptor: &str) -> bool {
    let selector = selector.trim();
    let selector = match selector.find(';') {
        Some(at) if selector.starts_with('L') && selector[..at].contains('/') => &selector[at + 1..],
        _ => selector,
    };
    if selector == "*" {
        return !name.starts_with('<');
    }
    if let Some(at) = selector.find('(') {
        return &selector[..at] == name && &selector[at..] == descriptor;
    }
    if let Some(prefix) = selector.strip_suffix('*') {
        return name.starts_with(prefix);
    }
    selector == name
}

/// Whether a mixin into the game class a handle stands for adds `interface` to it (a duck interface such as
/// `ServerPlayerEntityAccess` on `ServerPlayer`), directly or through the interface's own supertypes.
pub fn adds_interface(rt: &Rt<'_>, target_class: &str, interface: &str) -> bool {
    rt.state.mods.iter().flat_map(|def| def.mixins.iter()).any(|mixin| {
        let aims = mixin.targets.iter().any(|target| *target == target_class || mc::family(target) == mc::family(target_class) && mc::family(target) != mc::Family::Other);
        aims && mixin.class.interfaces.iter().any(|added| *added == interface || rt.is_subclass(added, interface))
    })
}

/// Runs the constructor of the mixin that adds `field` to the game object behind `handle`, once per object, so its
/// field initializers (`private final Map<...> tracked = new HashMap<>()`) take effect. Returns whether it ran.
pub fn initialize_fields(rt: &mut Rt<'_>, handle: &mc::Mc, target: &crate::value::Obj, field: &str) -> crate::class::JResult<bool> {
    let target_class = handle.class();
    let mut found = None;
    for def in &rt.state.mods {
        for mixin in def.mixins {
            let aims = mixin.targets.iter().any(|candidate| *candidate == target_class || mc::family(candidate) == mc::family(target_class) && mc::family(candidate) != mc::Family::Other);
            if aims && mixin.class.fields.iter().any(|candidate| candidate.name == field && !candidate.is_static) {
                found = Some(mixin.class);
            }
        }
    }
    let Some(class) = found else {
        return Ok(false);
    };
    let marker = (handle.attachment_key(), format!("\0init:{}", class.name));
    if rt.state.attachments.contains_key(&marker) {
        return Ok(false);
    }
    rt.state.attachments.insert(marker, Value::I(1));
    let Some(code) = class.methods.iter().find(|method| method.name == "<init>").and_then(|method| method.code) else {
        return Ok(false);
    };
    // The constructor's own arguments are the target's; field initializers do not use them.
    let parameters = class.methods.iter().find(|method| method.name == "<init>").map_or(0, |method| crate::descriptor::parameters(method.descriptor).len());
    let mut args = vec![Value::of(target.clone())];
    args.extend(std::iter::repeat_n(Value::null(), parameters));
    rt.enter(code, &args)?;
    Ok(true)
}

/// The game classes a server player is, most derived first: mixins into any of their constructors apply to it.
const PLAYER_CLASSES: [&str; 4] = ["net/minecraft/server/level/ServerPlayer", "net/minecraft/world/entity/player/Player", "net/minecraft/world/entity/LivingEntity", "net/minecraft/world/entity/Entity"];

/// A player was created (joined): mixins into the player's constructors run as the JVM would run them, field
/// initializers first, then `@Inject` handlers at the constructors' return.
pub fn construct_player(state: &mut ModState, host: &mut dyn Host, player: u128) -> Vec<String> {
    let this = Value::of(crate::value::Obj::mc(mc::Mc::Player(player)));
    let handle = mc::Mc::Player(player);
    let mut errors = Vec::new();
    let mut initialized = Vec::new();
    let mut handlers: Vec<(usize, &'static Injector)> = Vec::new();
    for (index, def) in state.mods.iter().enumerate() {
        for mixin in def.mixins {
            if !mixin.targets.iter().any(|target| PLAYER_CLASSES.contains(target)) {
                continue;
            }
            if mixin.class.fields.iter().any(|field| !field.is_static) {
                initialized.push((index, mixin.class));
            }
            for injector in mixin.injectors {
                let selector = injector.method.rsplit(';').next().unwrap_or(injector.method);
                let at_end = matches!(injector.at.point, Point::Tail | Point::Return);
                if matches!(injector.kind, InjectorKind::Inject) && at_end && selector.starts_with("<init>") {
                    handlers.push((index, injector));
                }
            }
        }
    }
    for (index, class) in initialized {
        state.current = index;
        let mut rt = Rt::new(state, host);
        let Some(field) = class.fields.iter().find(|field| !field.is_static) else {
            continue;
        };
        let target = match this.r() {
            Some(target) => target,
            None => continue,
        };
        if let Err(thrown) = initialize_fields(&mut rt, &handle, &target, field.name) {
            errors.push(format!("{} failed initializing its fields on a player: {}", class.name, rt.describe(&thrown)));
        }
    }
    handlers.sort_by_key(|(_, injector)| injector.priority);
    for (index, injector) in handlers {
        state.current = index;
        let mut rt = Rt::new(state, host);
        // The constructor's arguments, as far as Calcite models them: the entity type and the level. The rest (the
        // profile, client information) are null.
        let parameters = crate::descriptor::parameters(injector.handler_descriptor);
        let count = parameters.iter().position(|parameter| parameter.contains("CallbackInfo")).unwrap_or(0);
        let dimension = rt.host.player_position(player).map_or_else(|| "minecraft:overworld".to_owned(), |(_, dimension)| dimension);
        let mut args: Vec<Value> = parameters[..count]
            .iter()
            .map(|parameter| match *parameter {
                "Lnet/minecraft/world/entity/EntityType;" => mc::value(mc::Mc::MinecraftValue("EntityType.PLAYER")),
                "Lnet/minecraft/world/level/Level;" | "Lnet/minecraft/server/level/ServerLevel;" => mc::value(mc::Mc::Level(dimension.clone())),
                "Lcom/mojang/authlib/GameProfile;" => mc::value(mc::Mc::GameProfile(player)),
                _ => Value::null(),
            })
            .collect();
        if let Err(thrown) = run_injector(&mut rt, injector, &this, &mut args, None, false) {
            errors.push(format!("{} failed in {} at the player's construction: {}", injector.handler_name, injector.method, rt.describe(&thrown)));
        }
    }
    errors
}
