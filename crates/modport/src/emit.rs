//! Translating JVM bytecode into Rust.
//!
//! Each Java method becomes one Rust function. Operand stack entries and locals become typed Rust variables named by
//! position and kind (`s2i` is an `int` at stack depth 2, `l1a` a reference in local 1), so arithmetic compiles to plain
//! Rust arithmetic. Control flow becomes a loop over a `match` on the bytecode offset of each basic block, which keeps
//! every jump, loop and exception handler exactly as javac laid it out.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use calcite_modkit::{InjectorKind, Point};

use crate::analyze::{self, Stack};
use crate::bytecode::{self, Arith, Insn, Invoke, K, Op};
use crate::classfile::{ClassFile, Constant, ExceptionHandler, Member, MemberRef};
use crate::mixins::{AtSpec, MixinClass};
use crate::model::Batch;

#[derive(Default, Clone)]
pub struct Stats {
    /// Instructions that use client classes (they fail with NoClassDefFoundError if they ever run).
    pub client_references: usize,
    pub classes: usize,
    pub methods: usize,
    pub translated: usize,
    pub failed: Vec<String>,
    pub calls_internal: usize,
    pub calls_external: usize,
    pub calls_bridged: usize,
    pub unbridged: BTreeMap<String, usize>,
    pub fields_external: usize,
    pub fields_bridged: usize,
    pub unbridged_fields: BTreeMap<String, usize>,
    pub dynamic_unsupported: BTreeMap<String, usize>,
    pub mixins: usize,
    pub injectors: usize,
    pub injectors_woven: usize,
    pub injectors_applied: usize,
    pub not_applied: Vec<String>,
    pub injectors_vanilla: usize,
    pub injectors_bound: usize,
    pub unbound: BTreeMap<String, usize>,
    pub accessors: usize,
    pub client_mixins_skipped: usize,
    pub instructions: usize,
    /// Methods that use client-only classes (rendering, screens, input), which never run on a dedicated server.
    pub client_methods: usize,
    /// Methods nothing can call, left out of the generated code.
    pub unreachable: usize,
}

impl Stats {
    pub fn add(&mut self, other: &Stats) {
        self.classes += other.classes;
        self.methods += other.methods;
        self.translated += other.translated;
        self.failed.extend(other.failed.iter().cloned());
        self.calls_internal += other.calls_internal;
        self.calls_external += other.calls_external;
        self.calls_bridged += other.calls_bridged;
        for (key, count) in &other.unbridged {
            *self.unbridged.entry(key.clone()).or_default() += count;
        }
        self.fields_external += other.fields_external;
        self.fields_bridged += other.fields_bridged;
        for (key, count) in &other.unbridged_fields {
            *self.unbridged_fields.entry(key.clone()).or_default() += count;
        }
        for (key, count) in &other.dynamic_unsupported {
            *self.dynamic_unsupported.entry(key.clone()).or_default() += count;
        }
        self.mixins += other.mixins;
        self.injectors += other.injectors;
        self.injectors_woven += other.injectors_woven;
        self.injectors_applied += other.injectors_applied;
        self.not_applied.extend(other.not_applied.iter().cloned());
        self.injectors_vanilla += other.injectors_vanilla;
        self.injectors_bound += other.injectors_bound;
        for (key, count) in &other.unbound {
            *self.unbound.entry(key.clone()).or_default() += count;
        }
        self.accessors += other.accessors;
        self.client_mixins_skipped += other.client_mixins_skipped;
        self.instructions += other.instructions;
        self.client_references += other.client_references;
        self.client_methods += other.client_methods;
        self.unreachable += other.unreachable;
    }
}

/// How references to a mixin's own class are redirected while translating the mixin's code.
pub struct Rewrite<'a> {
    pub mixin: &'a MixinClass,
    pub mixin_class: &'a ClassFile,
    pub target: String,
    /// The target is a class of a converted mod, so the mixin's members are merged into it.
    pub merged: bool,
}

impl Rewrite<'_> {
    fn owner(&self, member: &MemberRef) -> String {
        if member.owner != self.mixin.name {
            return member.owner.clone();
        }
        if self.merged || self.mixin.is_shadow(&member.name) {
            return self.target.clone();
        }
        let declared = self.mixin_class.methods.iter().any(|method| method.name == member.name && method.descriptor == member.descriptor)
            || self.mixin_class.fields.iter().any(|field| field.name == member.name);
        if declared { member.owner.clone() } else { self.target.clone() }
    }
}

/// An injector of a mixin woven into the method being translated.
pub struct Woven {
    pub kind: InjectorKind,
    pub at: AtSpec,
    pub handler_path: String,
    pub handler_descriptor: String,
    pub handler_static: bool,
    pub cancellable: bool,
    pub index: i32,
    pub label: String,
    pub constant: Option<crate::classfile::AnnotationValue>,
}

/// Marks the error of a method that only a game client could run.
pub const CLIENT_ONLY: &str = "client only: uses ";

fn is_client_class(class: &str) -> bool {
    let class = class.trim_start_matches('[').trim_start_matches('L');
    class.starts_with("net/minecraft/client/") || class.starts_with("com/mojang/blaze3d/") || class.starts_with("org/lwjgl/")
}

/// A client-only class an instruction uses, if any.
fn client_reference(insn: &Insn) -> Option<String> {
    let class = match &insn.op {
        Op::Invoke(_, member) | Op::GetField(member) | Op::PutField(member) | Op::GetStatic(member) | Op::PutStatic(member) => {
            if is_client_class(&member.owner) || member.descriptor.contains("Lnet/minecraft/client/") || member.descriptor.contains("Lcom/mojang/blaze3d/") {
                Some(member.owner.clone())
            } else {
                None
            }
        }
        Op::New(class) | Op::CheckCast(class) | Op::InstanceOf(class) | Op::ANewArray(class) => is_client_class(class).then(|| class.clone()),
        _ => None,
    };
    class
}

/// Bytecode offsets above any real one, used for the shared exception dispatch blocks.
const DISPATCH_BASE: u32 = 0x4000_0000;

pub fn rust_string(text: &str) -> String {
    format!("{text:?}")
}

fn int_literal(value: i32) -> String {
    if value == i32::MIN { "i32::MIN".to_owned() } else { format!("{value}i32") }
}

fn long_literal(value: i64) -> String {
    if value == i64::MIN { "i64::MIN".to_owned() } else { format!("{value}i64") }
}

fn float_literal(value: f32) -> String {
    format!("f32::from_bits({:#x})", value.to_bits())
}

fn double_literal(value: f64) -> String {
    format!("f64::from_bits({:#x})", value.to_bits())
}

fn var(prefix: char, index: usize, kind: K) -> String {
    format!("{prefix}{index}{}", kind.suffix())
}

fn wrap_value(name: &str, kind: K) -> String {
    match kind {
        K::I => format!("Value::I({name})"),
        K::J => format!("Value::J({name})"),
        K::F => format!("Value::F({name})"),
        K::D => format!("Value::D({name})"),
        K::A => format!("Value::R({name}.clone())"),
    }
}

fn access(kind: K) -> &'static str {
    match kind {
        K::I => ".i()",
        K::J => ".j()",
        K::F => ".f()",
        K::D => ".d()",
        K::A => ".r()",
    }
}

fn default_of(kind: K) -> &'static str {
    match kind {
        K::I => "0i32",
        K::J => "0i64",
        K::F => "0f32",
        K::D => "0f64",
        K::A => "None",
    }
}

fn rust_type(kind: K) -> &'static str {
    match kind {
        K::I => "i32",
        K::J => "i64",
        K::F => "f32",
        K::D => "f64",
        K::A => "Ref",
    }
}

/// Parses a mixin `@At` target such as `Lnet/minecraft/Foo;bar(I)V` into owner, name and descriptor; parts left out
/// of the target match anything.
fn invoke_target(target: &str) -> (Option<String>, String, Option<String>) {
    let (owner, rest) = match target.find(';') {
        Some(at) if target.starts_with('L') => (Some(target[1..at].to_owned()), &target[at + 1..]),
        _ => match target.rfind('.') {
            Some(at) if !target[..at].contains('(') => (Some(target[..at].to_owned()), &target[at + 1..]),
            _ => (None, target),
        },
    };
    match rest.find('(') {
        Some(at) => (owner, rest[..at].to_owned(), Some(rest[at..].to_owned())),
        None => (owner, rest.to_owned(), None),
    }
}

fn matches_invoke(target: &str, member: &MemberRef) -> bool {
    let (owner, name, descriptor) = invoke_target(target);
    owner.is_none_or(|owner| owner == member.owner) && name == member.name && descriptor.is_none_or(|descriptor| descriptor == member.descriptor)
}

pub struct Method<'a> {
    pub batch: &'a Batch,
    pub class: &'a ClassFile,
    pub member: &'a Member,
    pub rewrite: Option<&'a Rewrite<'a>>,
    pub woven: &'a [Woven],
    pub woven_classes: &'a HashSet<String>,
    pub mixin_targets: &'a HashMap<String, Vec<String>>,
    pub stats: &'a mut Stats,
    pub applied: &'a mut HashMap<String, usize>,
}

struct Body<'a, 'b> {
    method: &'b mut Method<'a>,
    insns: Vec<Insn>,
    before: Vec<Option<Stack>>,
    handlers: Vec<ExceptionHandler>,
    vars: BTreeSet<(String, K)>,
    out: String,
    returnable: bool,
    invoke_counts: HashMap<usize, i32>,
    last_return: Option<usize>,
    /// Shared exception dispatch blocks, one per distinct set of covering handlers: (handler indices, block offset).
    dispatchers: Vec<(Vec<usize>, u32)>,
}

impl Method<'_> {
    /// Translates the method into a Rust function named `name`.
    pub fn translate(&mut self, name: &str) -> Result<String, String> {
        let code = self.member.code.as_ref().ok_or("no code")?;
        let insns = bytecode::decode(&code.bytes, self.class).map_err(|error| error.0)?;
        // Instructions that use client classes are translated too: as on a dedicated server, they fail with
        // NoClassDefFoundError only if they run (a method that checks isClientSide first never reaches them).
        self.stats.client_references += insns.iter().filter(|insn| client_reference(insn).is_some()).count();
        let flow = analyze::analyze(&insns, &code.handlers)?;
        self.stats.instructions += insns.len();
        let last_return = insns.iter().rposition(|insn| matches!(insn.op, Op::Return(_)));
        let mut body = Body {
            returnable: !self.member.descriptor.ends_with(")V"),
            method: self,
            insns,
            before: flow.before,
            handlers: code.handlers.clone(),
            vars: BTreeSet::new(),
            out: String::new(),
            invoke_counts: HashMap::new(),
            last_return,
            dispatchers: Vec::new(),
        };
        body.emit()?;
        let mut text = String::new();
        let _ = writeln!(text, "pub fn {name}(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {{");
        for (var, kind) in &body.vars {
            if var == "caught" {
                let _ = writeln!(text, "let mut caught_exception: Option<Thrown> = None;");
                continue;
            }
            let _ = writeln!(text, "let mut {var}: {} = {};", rust_type(*kind), default_of(*kind));
        }
        text.push_str(&body.out);
        text.push_str("}\n");
        Ok(text)
    }
}

impl Body<'_, '_> {
    fn declare(&mut self, name: &str, kind: K) -> String {
        self.vars.insert((name.to_owned(), kind));
        name.to_owned()
    }

    fn stack(&mut self, depth: usize, kind: K) -> String {
        let name = var('s', depth, kind);
        self.declare(&name, kind)
    }

    fn local(&mut self, index: u16, kind: K) -> String {
        let name = var('l', usize::from(index), kind);
        self.declare(&name, kind)
    }

    fn member(&self, member: &MemberRef) -> MemberRef {
        match self.method.rewrite {
            Some(rewrite) => MemberRef { owner: rewrite.owner(member), ..member.clone() },
            None => member.clone(),
        }
    }

    /// Where an exception thrown at `pc` goes: a shared dispatch block for the handlers covering `pc`, or out of the
    /// method when none does.
    fn dispatch(&mut self, pc: u32, thrown: &str) -> String {
        let covering: Vec<usize> = self.handlers.iter().enumerate().filter(|(_, handler)| pc >= handler.start && pc < handler.end).map(|(index, _)| index).collect();
        if covering.is_empty() {
            return format!("{{ return Err({thrown}); }}");
        }
        let block = match self.dispatchers.iter().find(|(set, _)| *set == covering) {
            Some((_, block)) => *block,
            None => {
                let block = DISPATCH_BASE + self.dispatchers.len() as u32;
                self.dispatchers.push((covering, block));
                block
            }
        };
        self.vars.insert(("caught".to_owned(), K::A));
        format!("{{ caught_exception = Some({thrown}); pc = {block}; continue 'run; }}")
    }

    /// The shared dispatch blocks: test the caught exception against each handler in order.
    fn dispatch_blocks(&mut self) -> String {
        let mut text = String::new();
        let slot = self.stack(0, K::A);
        for (set, block) in self.dispatchers.clone() {
            let _ = write!(text, "{block} => {{ let Some(thrown) = caught_exception.take() else {{ return Err(rt.unsupported(\"a lost exception\")); }}; ");
            let mut caught_all = false;
            for index in set {
                let handler = self.handlers[index].clone();
                match &handler.catch {
                    None => {
                        let _ = write!(text, "{slot} = Some(thrown.0); pc = {}; continue 'run; ", handler.handler);
                        caught_all = true;
                        break;
                    }
                    Some(class) => {
                        let _ = write!(text, "if rt.instance_of(&Some(thrown.0.clone()), {}) {{ {slot} = Some(thrown.0); pc = {}; continue 'run; }} ", rust_string(class), handler.handler);
                    }
                }
            }
            if !caught_all {
                text.push_str("return Err(thrown); ");
            }
            text.push_str("}\n");
        }
        text
    }

    /// An expression of type `JResult<T>` turned into its value, with exceptions going to the handlers covering `pc`.
    fn fallible(&mut self, expression: &str, pc: u32) -> String {
        let covered = self.handlers.iter().any(|handler| pc >= handler.start && pc < handler.end);
        if !covered {
            return format!("{expression}?");
        }
        let dispatch = self.dispatch(pc, "thrown");
        format!("match {expression} {{ Ok(value) => value, Err(thrown) => {dispatch} }}")
    }

    fn leaders(&self) -> BTreeSet<u32> {
        let mut leaders = BTreeSet::new();
        leaders.insert(0);
        for (index, insn) in self.insns.iter().enumerate() {
            for target in insn.op.targets() {
                leaders.insert(target);
            }
            if (insn.op.ends_flow() || matches!(insn.op, Op::If(..) | Op::IfCmp(..) | Op::IfRef(..) | Op::IfNull(..))) && index + 1 < self.insns.len() {
                leaders.insert(self.insns[index + 1].pc);
            }
        }
        for handler in &self.handlers {
            leaders.insert(handler.handler);
        }
        leaders
    }

    fn emit(&mut self) -> Result<(), String> {
        self.emit_arguments();
        self.emit_head_injectors();
        let leaders = self.leaders();
        self.out.push_str("let mut pc: u32 = 0;\n'run: loop {\nmatch pc {\n");
        let mut index = 0;
        while index < self.insns.len() {
            let start_pc = self.insns[index].pc;
            let reachable = self.before[index].is_some();
            let mut end = index + 1;
            while end < self.insns.len() && !leaders.contains(&self.insns[end].pc) {
                end += 1;
            }
            if reachable {
                let _ = writeln!(self.out, "{start_pc} => {{");
                let mut falls_through = true;
                for at in index..end {
                    let Some(stack) = self.before[at].clone() else {
                        falls_through = false;
                        break;
                    };
                    let insn = self.insns[at].clone();
                    let code = self.emit_insn(at, &insn, &stack)?;
                    if !code.is_empty() {
                        let _ = writeln!(self.out, "{code}");
                    }
                    falls_through = !insn.op.ends_flow();
                }
                if falls_through && end < self.insns.len() {
                    let _ = writeln!(self.out, "pc = {}; continue 'run;", self.insns[end].pc);
                } else if falls_through {
                    self.out.push_str("return Err(rt.unsupported(\"falling off the end of a method\"));\n");
                }
                self.out.push_str("}\n");
            }
            index = end;
        }
        let blocks = self.dispatch_blocks();
        self.out.push_str(&blocks);
        self.out.push_str("_ => return Err(rt.unsupported(\"a jump to an unknown offset\")),\n}\n}\n");
        Ok(())
    }

    fn emit_arguments(&mut self) {
        let mut slot: u16 = 0;
        let mut position = 0usize;
        if !self.method.member.is_static() {
            let this = self.local(0, K::A);
            let _ = writeln!(self.out, "    {this} = args.first().and_then(Value::r);");
            slot = 1;
            position = 1;
        }
        for kind in analyze::parameters(&self.method.member.descriptor) {
            let name = self.local(slot, kind);
            let _ = writeln!(self.out, "    {name} = args.get({position}).map_or({}, |value| value{});", default_of(kind), access(kind));
            slot += if kind.wide() { 2 } else { 1 };
            position += 1;
        }
    }

    /// The handler's arguments for a callback injector: the mixin instance, the target's arguments, the callback info,
    /// then defaults for captured locals.
    fn injector_arguments(&mut self, woven: &Woven, callback: &str) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !woven.handler_static && !self.method.member.is_static() {
            parts.push("Value::R(l0a.clone())".to_owned());
            self.local(0, K::A);
        }
        let parameters = analyze::parameters(&self.method.member.descriptor);
        let handler_parameters = calcite_modkit::descriptor::parameters(&woven.handler_descriptor);
        let wants_info = handler_parameters.iter().position(|parameter| parameter.contains("CallbackInfo"));
        let passed = wants_info.unwrap_or(0).min(parameters.len());
        let mut slot: u16 = u16::from(!self.method.member.is_static());
        for kind in parameters.iter().take(passed) {
            let name = self.local(slot, *kind);
            parts.push(wrap_value(&name, *kind));
            slot += if kind.wide() { 2 } else { 1 };
        }
        if wants_info.is_some() {
            parts.push(format!("Value::of({callback}.clone())"));
            for extra in handler_parameters.iter().skip(wants_info.unwrap_or(0) + 1) {
                parts.push(match K::of_descriptor(extra) {
                    Some(K::A) | None => "Value::null()".to_owned(),
                    Some(kind) => wrap_value(default_of(kind), kind),
                });
            }
        }
        format!("&[{}]", parts.join(", "))
    }

    fn early_return(&self, callback: &str) -> String {
        if self.returnable {
            let kind = analyze::returns(&self.method.member.descriptor).unwrap_or(K::A);
            let wanted = match kind {
                K::I => 'I',
                K::J => 'J',
                K::F => 'F',
                K::D => 'D',
                K::A => 'L',
            };
            format!("{{ let (cancelled, value) = calcite_modkit::mixin::callback_state(&{callback}); if cancelled {{ return Ok(calcite_modkit::rt::conform(b'{wanted}', &value.unwrap_or_default())); }} }}")
        } else {
            format!("if calcite_modkit::mixin::callback_state(&{callback}).0 {{ return Ok(Value::Void); }}")
        }
    }

    fn mark_applied(&mut self, woven: &Woven) {
        *self.method.applied.entry(woven.label.clone()).or_default() += 1;
    }

    fn emit_head_injectors(&mut self) {
        let woven: Vec<&Woven> = self.method.woven.iter().filter(|woven| woven.at.point == Point::Head).collect();
        for woven in woven {
            match woven.kind {
                InjectorKind::Inject => {
                    let arguments = self.injector_arguments(woven, "info");
                    let early = self.early_return("info");
                    let _ = writeln!(self.out, "    {{ let info = calcite_modkit::mixin::callback({}, {}, None); rt.enter({}, {arguments})?; {early} }}", woven.cancellable, self.returnable, woven.handler_path);
                    self.mark_applied(woven);
                }
                InjectorKind::ModifyVariable => {
                    let handler_parameters = calcite_modkit::descriptor::parameters(&woven.handler_descriptor);
                    let Some(kind) = handler_parameters.first().and_then(|parameter| K::of_descriptor(parameter)) else {
                        continue;
                    };
                    let slot = if woven.index >= 0 {
                        u16::try_from(woven.index).unwrap_or(0)
                    } else {
                        let mut slot = u16::from(!self.method.member.is_static());
                        let mut found = None;
                        for parameter in analyze::parameters(&self.method.member.descriptor) {
                            if parameter == kind && found.is_none() {
                                found = Some(slot);
                            }
                            slot += if parameter.wide() { 2 } else { 1 };
                        }
                        let Some(found) = found else {
                            continue;
                        };
                        found
                    };
                    let local = self.local(slot, kind);
                    let this = if woven.handler_static { String::new() } else { "Value::R(l0a.clone()), ".to_owned() };
                    let _ = writeln!(self.out, "    {local} = rt.enter({}, &[{this}{}])?{};", woven.handler_path, wrap_value(&local, kind), access(kind));
                    self.mark_applied(woven);
                }
                _ => {}
            }
        }
    }

    fn return_code(&mut self, at: usize, kind: Option<K>, stack: &Stack) -> String {
        let pc = self.insns[at].pc;
        let value = match kind {
            Some(kind) => {
                let name = self.stack(stack.len() - 1, kind);
                wrap_value(&name, kind)
            }
            None => "Value::Void".to_owned(),
        };
        let return_injectors: Vec<usize> = self
            .method
            .woven
            .iter()
            .enumerate()
            .filter(|(_, woven)| match woven.at.point {
                Point::Return => true,
                Point::Tail => Some(at) == self.last_return,
                _ => false,
            })
            .map(|(index, _)| index)
            .collect();
        if return_injectors.is_empty() {
            return format!("return Ok({value});");
        }
        let mut text = format!("let mut returned: Value = {value}; ");
        for index in return_injectors {
            let woven = &self.method.woven[index];
            let this = if woven.handler_static || self.method.member.is_static() { String::new() } else { "Value::R(l0a.clone()), ".to_owned() };
            match woven.kind {
                InjectorKind::Inject => {
                    let arguments = self.injector_arguments(&self.method.woven[index], "info");
                    let woven = &self.method.woven[index];
                    let call = self.fallible(&format!("rt.enter({}, {arguments})", woven.handler_path), pc);
                    let _ = write!(
                        text,
                        "{{ let info = calcite_modkit::mixin::callback({}, {}, Some(returned.clone())); {call}; let (cancelled, value) = calcite_modkit::mixin::callback_state(&info); if cancelled {{ if let Some(value) = value {{ returned = value; }} }} }} ",
                        woven.cancellable, self.returnable
                    );
                }
                InjectorKind::ModifyReturnValue => {
                    let call = self.fallible(&format!("rt.enter({}, &[{this}returned.clone()])", woven.handler_path), pc);
                    let _ = write!(text, "returned = {call}; ");
                }
                _ => continue,
            }
            let woven = &self.method.woven[index];
            *self.method.applied.entry(woven.label.clone()).or_default() += 1;
        }
        if let Some(kind) = kind {
            let wanted = match kind {
                K::I => 'I',
                K::J => 'J',
                K::F => 'F',
                K::D => 'D',
                K::A => 'L',
            };
            let _ = write!(text, "return Ok(calcite_modkit::rt::conform(b'{wanted}', &returned));");
        } else {
            text.push_str("let _ = returned; return Ok(Value::Void);");
        }
        text
    }

    #[allow(clippy::too_many_lines)]
    fn emit_insn(&mut self, at: usize, insn: &Insn, stack: &Stack) -> Result<String, String> {
        let pc = insn.pc;
        let depth = stack.len();
        let top = |offset: usize| -> (usize, K) { (depth - 1 - offset, stack[depth - 1 - offset]) };
        Ok(match &insn.op {
            Op::Nop | Op::MonitorEnter | Op::MonitorExit | Op::Pop => String::new(),
            Op::Int(value) => self.constant_code(at, depth, K::I, int_literal(*value), &crate::classfile::AnnotationValue::Int(*value)),
            Op::Long(value) => self.constant_code(at, depth, K::J, long_literal(*value), &crate::classfile::AnnotationValue::Long(*value)),
            Op::Float(value) => self.constant_code(at, depth, K::F, float_literal(*value), &crate::classfile::AnnotationValue::Float(*value)),
            Op::Double(value) => self.constant_code(at, depth, K::D, double_literal(*value), &crate::classfile::AnnotationValue::Double(*value)),
            Op::Null => format!("{} = None;", self.stack(depth, K::A)),
            Op::Ldc(constant) => match constant {
                Constant::Int(value) => self.constant_code(at, depth, K::I, int_literal(*value), &crate::classfile::AnnotationValue::Int(*value)),
                Constant::Float(value) => self.constant_code(at, depth, K::F, float_literal(*value), &crate::classfile::AnnotationValue::Float(*value)),
                Constant::Long(value) => self.constant_code(at, depth, K::J, long_literal(*value), &crate::classfile::AnnotationValue::Long(*value)),
                Constant::Double(value) => self.constant_code(at, depth, K::D, double_literal(*value), &crate::classfile::AnnotationValue::Double(*value)),
                Constant::Str(text) => {
                    let target = self.stack(depth, K::A);
                    let replaced = self.constant_code(at, depth, K::A, format!("Some(rt.intern({}))", rust_string(text)), &crate::classfile::AnnotationValue::Str(text.clone()));
                    if replaced.is_empty() { format!("{target} = Some(rt.intern({}));", rust_string(text)) } else { replaced }
                }
                Constant::Class(name) => {
                    let class = if self.method.rewrite.is_some_and(|rewrite| rewrite.mixin.name == *name) { self.method.rewrite.map(|rewrite| rewrite.target.clone()).unwrap_or_default() } else { name.clone() };
                    format!("{} = Some(Obj::class({}));", self.stack(depth, K::A), rust_string(&class))
                }
                Constant::MethodType(descriptor) => format!("{} = Some(Obj::string({}));", self.stack(depth, K::A), rust_string(descriptor)),
                Constant::Handle(handle) => format!("{} = Some(Obj::string({}));", self.stack(depth, K::A), rust_string(&format!("{}.{}", handle.member.owner, handle.member.name))),
                Constant::Dynamic(name) => {
                    let code = format!("Err::<Ref, Thrown>(rt.unsupported({}))", rust_string(&format!("dynamic constant {name}")));
                    let value = self.fallible(&code, pc);
                    *self.method.stats.dynamic_unsupported.entry("condy".to_owned()).or_default() += 1;
                    format!("{} = {value};", self.stack(depth, K::A))
                }
            },
            Op::Load(kind, index) => {
                let local = self.local(*index, *kind);
                let target = self.stack(depth, *kind);
                if *kind == K::A { format!("{target} = {local}.clone();") } else { format!("{target} = {local};") }
            }
            Op::Store(kind, index) => {
                let local = self.local(*index, *kind);
                let source = self.stack(depth - 1, *kind);
                if *kind == K::A { format!("{local} = {source}.take();") } else { format!("{local} = {source};") }
            }
            Op::Iinc(index, delta) => {
                let local = self.local(*index, K::I);
                format!("{local} = {local}.wrapping_add({});", int_literal(*delta))
            }
            Op::ArrayLoad(kind) => {
                let element = match kind {
                    b'J' => K::J,
                    b'F' => K::F,
                    b'D' => K::D,
                    b'A' => K::A,
                    _ => K::I,
                };
                let array = self.stack(depth - 2, K::A);
                let index = self.stack(depth - 1, K::I);
                let load = self.fallible(&format!("rt.array_load(&{array}, {index})"), pc);
                let target = self.stack(depth - 2, element);
                format!("{target} = {load}{};", access(element))
            }
            Op::ArrayStore(kind) => {
                let element = match kind {
                    b'J' => K::J,
                    b'F' => K::F,
                    b'D' => K::D,
                    b'A' => K::A,
                    _ => K::I,
                };
                let array = self.stack(depth - 3, K::A);
                let index = self.stack(depth - 2, K::I);
                let value = self.stack(depth - 1, element);
                let store = self.fallible(&format!("rt.array_store(&{array}, {index}, {})", wrap_value(&value, element)), pc);
                format!("{store};")
            }
            Op::Pop2 => String::new(),
            Op::Dup => {
                let (from, kind) = top(0);
                self.copy(from, depth, kind)
            }
            Op::DupX1 => {
                let (d1, k1) = top(0);
                let (d2, k2) = top(1);
                // [v2, v1] -> [v1, v2, v1]
                let mut text = self.copy(d1, depth, k1);
                text.push_str(&self.copy(d2, d1, k2));
                text.push_str(&self.copy(depth, d2, k1));
                text
            }
            Op::DupX2 | Op::Dup2 | Op::Dup2X1 | Op::Dup2X2 | Op::Swap => {
                let after = analyze::effect(&insn.op, stack.clone())?;
                self.shuffle(&insn.op, stack, &after)
            }
            Op::Arith(kind, op) => {
                let left = self.stack(depth - 2, *kind);
                let shift = matches!(op, Arith::Shl | Arith::Shr | Arith::Ushr);
                let right = self.stack(depth - 1, if shift { K::I } else { *kind });
                let expression = match (kind, op) {
                    (K::I | K::J, Arith::Add) => format!("{left}.wrapping_add({right})"),
                    (K::I | K::J, Arith::Sub) => format!("{left}.wrapping_sub({right})"),
                    (K::I | K::J, Arith::Mul) => format!("{left}.wrapping_mul({right})"),
                    (K::I, Arith::Div) => self.fallible(&format!("rt.idiv({left}, {right})"), pc),
                    (K::I, Arith::Rem) => self.fallible(&format!("rt.irem({left}, {right})"), pc),
                    (K::J, Arith::Div) => self.fallible(&format!("rt.ldiv({left}, {right})"), pc),
                    (K::J, Arith::Rem) => self.fallible(&format!("rt.lrem({left}, {right})"), pc),
                    (K::I | K::J, Arith::Shl) => format!("{left}.wrapping_shl({right} as u32)"),
                    (K::I | K::J, Arith::Shr) => format!("{left}.wrapping_shr({right} as u32)"),
                    (K::I, Arith::Ushr) => format!("(({left} as u32).wrapping_shr({right} as u32)) as i32"),
                    (K::J, Arith::Ushr) => format!("(({left} as u64).wrapping_shr({right} as u32)) as i64"),
                    (K::I | K::J, Arith::And) => format!("{left} & {right}"),
                    (K::I | K::J, Arith::Or) => format!("{left} | {right}"),
                    (K::I | K::J, Arith::Xor) => format!("{left} ^ {right}"),
                    (_, Arith::Add) => format!("{left} + {right}"),
                    (_, Arith::Sub) => format!("{left} - {right}"),
                    (_, Arith::Mul) => format!("{left} * {right}"),
                    (_, Arith::Div) => format!("{left} / {right}"),
                    (_, Arith::Rem) => format!("{left} % {right}"),
                    _ => return Err(format!("bad arithmetic {op:?} on {kind:?}")),
                };
                format!("{left} = {expression};")
            }
            Op::Neg(kind) => {
                let value = self.stack(depth - 1, *kind);
                match kind {
                    K::I | K::J => format!("{value} = {value}.wrapping_neg();"),
                    _ => format!("{value} = -{value};"),
                }
            }
            Op::Convert(from, to) => {
                let source = self.stack(depth - 1, *from);
                let target = self.stack(depth - 1, *to);
                format!("{target} = {source} as {};", rust_type(*to))
            }
            Op::Narrow(kind) => {
                let value = self.stack(depth - 1, K::I);
                let through = match kind {
                    b'B' => "i8",
                    b'C' => "u16",
                    _ => "i16",
                };
                format!("{value} = ({value} as {through}) as i32;")
            }
            Op::Lcmp => {
                let left = self.stack(depth - 2, K::J);
                let right = self.stack(depth - 1, K::J);
                let target = self.stack(depth - 2, K::I);
                format!("{target} = {left}.cmp(&{right}) as i32;")
            }
            Op::Fcmp(nan) | Op::Dcmp(nan) => {
                let kind = if matches!(insn.op, Op::Fcmp(_)) { K::F } else { K::D };
                let left = self.stack(depth - 2, kind);
                let right = self.stack(depth - 1, kind);
                let target = self.stack(depth - 2, K::I);
                format!("{target} = if {left} > {right} {{ 1 }} else if {left} == {right} {{ 0 }} else if {left} < {right} {{ -1 }} else {{ {nan} }};")
            }
            Op::If(cond, target) => {
                let value = self.stack(depth - 1, K::I);
                format!("if {value} {} 0 {{ pc = {target}; continue 'run; }}", cond.rust())
            }
            Op::IfCmp(cond, target) => {
                let left = self.stack(depth - 2, K::I);
                let right = self.stack(depth - 1, K::I);
                format!("if {left} {} {right} {{ pc = {target}; continue 'run; }}", cond.rust())
            }
            Op::IfRef(equal, target) => {
                let left = self.stack(depth - 2, K::A);
                let right = self.stack(depth - 1, K::A);
                format!("if {}Rt::strings_equal(&{left}, &{right}) {{ pc = {target}; continue 'run; }}", if *equal { "" } else { "!" })
            }
            Op::IfNull(null, target) => {
                let value = self.stack(depth - 1, K::A);
                format!("if {value}.is_{}() {{ pc = {target}; continue 'run; }}", if *null { "none" } else { "some" })
            }
            Op::Goto(target) => format!("pc = {target}; continue 'run;"),
            Op::Jsr(_) | Op::Ret(_) => return Err("jsr/ret".to_owned()),
            Op::TableSwitch { default, low, targets } => {
                let value = self.stack(depth - 1, K::I);
                let mut text = format!("pc = match {value} {{ ");
                for (offset, target) in targets.iter().enumerate() {
                    let key = i64::from(*low) + offset as i64;
                    let _ = write!(text, "{} => {target}, ", int_literal(key as i32));
                }
                let _ = write!(text, "_ => {default} }}; continue 'run;");
                text
            }
            Op::LookupSwitch { default, pairs } => {
                let value = self.stack(depth - 1, K::I);
                let mut text = format!("pc = match {value} {{ ");
                for (key, target) in pairs {
                    let _ = write!(text, "{} => {target}, ", int_literal(*key));
                }
                let _ = write!(text, "_ => {default} }}; continue 'run;");
                text
            }
            Op::Return(kind) => self.return_code(at, *kind, stack),
            Op::GetStatic(member) => {
                let member = self.member(member);
                let kind = K::of_descriptor(&member.descriptor).ok_or("void field")?;
                let owner = self.method.batch.field_owner(&member.owner, &member.name).unwrap_or_else(|| member.owner.clone());
                if self.method.batch.class(&owner).is_none() {
                    self.method.stats.fields_external += 1;
                    if calcite_modkit::mc::knows_static(&owner, &member.name, &member.descriptor) {
                        self.method.stats.fields_bridged += 1;
                    } else {
                        *self.method.stats.unbridged_fields.entry(format!("static {owner}.{}", member.name)).or_default() += 1;
                    }
                }
                let read = self.fallible(&format!("rt.get_static_at({}, {}, {}, {})", next_site(), rust_string(&owner), rust_string(&member.name), rust_string(&member.descriptor)), pc);
                format!("{} = {read}{};", self.stack(depth, kind), access(kind))
            }
            Op::PutStatic(member) => {
                let member = self.member(member);
                let kind = K::of_descriptor(&member.descriptor).ok_or("void field")?;
                let owner = self.method.batch.field_owner(&member.owner, &member.name).unwrap_or_else(|| member.owner.clone());
                let value = self.stack(depth - 1, kind);
                let write = self.fallible(&format!("rt.put_static_at({}, {}, {}, {})", next_site(), rust_string(&owner), rust_string(&member.name), wrap_value(&value, kind)), pc);
                format!("{write};")
            }
            Op::GetField(member) => {
                let member = self.member(member);
                let kind = K::of_descriptor(&member.descriptor).ok_or("void field")?;
                self.count_field(&member);
                let target = self.stack(depth - 1, K::A);
                let getter = if is_state_cache_field(&member.owner, &member.name) { "state_field(".to_owned() } else { format!("get_field_at({}, ", next_site()) };
                let read = self.fallible(&format!("rt.{getter}{}, {}, {}, &{target})", rust_string(&member.owner), rust_string(&member.name), rust_string(&member.descriptor)), pc);
                format!("{} = {read}{};", self.stack(depth - 1, kind), access(kind))
            }
            Op::PutField(member) => {
                let member = self.member(member);
                let kind = K::of_descriptor(&member.descriptor).ok_or("void field")?;
                let target = self.stack(depth - 2, K::A);
                let value = self.stack(depth - 1, kind);
                let write = self.fallible(&format!("rt.put_field_at({}, {}, {}, &{target}, {})", next_site(), rust_string(&member.owner), rust_string(&member.name), wrap_value(&value, kind)), pc);
                format!("{write};")
            }
            Op::Invoke(kind, member) => {
                let member = self.member(member);
                self.invoke_code(at, *kind, &member, stack)?
            }
            Op::InvokeDynamic { bootstrap, name, descriptor } => self.dynamic_code(pc, *bootstrap, name, descriptor, stack)?,
            Op::New(class) => {
                let class = self.rename(class);
                let created = self.fallible(&format!("rt.new_object({})", rust_string(&class)), pc);
                format!("{} = {created};", self.stack(depth, K::A))
            }
            Op::NewArray(kind) => {
                let length = self.stack(depth - 1, K::I);
                let created = self.fallible(&format!("rt.new_array(b'{}', {length})", char::from(*kind)), pc);
                format!("{} = {created};", self.stack(depth - 1, K::A))
            }
            Op::ANewArray(class) => {
                let length = self.stack(depth - 1, K::I);
                let created = self.fallible(&format!("rt.new_ref_array({}, {length})", rust_string(class)), pc);
                format!("{} = {created};", self.stack(depth - 1, K::A))
            }
            Op::MultiANewArray(descriptor, dimensions) => {
                let count = usize::from(*dimensions);
                let lengths: Vec<String> = (0..count).map(|offset| self.stack(depth - count + offset, K::I)).collect();
                let created = self.fallible(&format!("rt.new_multi_array({}, &[{}])", rust_string(descriptor), lengths.join(", ")), pc);
                format!("{} = {created};", self.stack(depth - count, K::A))
            }
            Op::ArrayLength => {
                let array = self.stack(depth - 1, K::A);
                let length = self.fallible(&format!("rt.array_length(&{array})"), pc);
                format!("{} = {length};", self.stack(depth - 1, K::I))
            }
            Op::AThrow => {
                let value = self.stack(depth - 1, K::A);
                let dispatch = self.dispatch(pc, "thrown");
                format!("let thrown = rt.throw_ref({value}.take()); {dispatch}")
            }
            Op::CheckCast(class) => {
                let class = self.rename(class);
                let value = self.stack(depth - 1, K::A);
                let cast = self.fallible(&format!("rt.check_cast({value}.take(), {})", rust_string(&class)), pc);
                format!("{value} = {cast};")
            }
            Op::InstanceOf(class) => {
                let class = self.rename(class);
                let value = self.stack(depth - 1, K::A);
                format!("{} = i32::from(rt.instance_of(&{value}, {}));", self.stack(depth - 1, K::I), rust_string(&class))
            }
        })
    }

    /// Mixin code that names its own class means the target class.
    fn rename(&self, class: &str) -> String {
        match self.method.rewrite {
            Some(rewrite) if rewrite.mixin.name == class && rewrite.merged => rewrite.target.clone(),
            _ => class.to_owned(),
        }
    }

    fn constant_code(&mut self, at: usize, depth: usize, kind: K, literal: String, value: &crate::classfile::AnnotationValue) -> String {
        let target = self.stack(depth, kind);
        let modifier = self.method.woven.iter().position(|woven| woven.kind == InjectorKind::ModifyConstant && constant_matches(woven.constant.as_ref(), value));
        let Some(index) = modifier else {
            return format!("{target} = {literal};");
        };
        let pc = self.insns[at].pc;
        let woven = &self.method.woven[index];
        let this = if woven.handler_static || self.method.member.is_static() { String::new() } else { "Value::R(l0a.clone()), ".to_owned() };
        let path = woven.handler_path.clone();
        let label = woven.label.clone();
        let call = self.fallible(&format!("rt.enter({path}, &[{this}{}])", wrap_value(&literal, kind)), pc);
        *self.method.applied.entry(label).or_default() += 1;
        format!("{target} = {call}{};", access(kind))
    }

    fn copy(&mut self, from: usize, to: usize, kind: K) -> String {
        let source = self.stack(from, kind);
        let target = self.stack(to, kind);
        if kind == K::A { format!("{target} = {source}.clone(); ") } else { format!("{target} = {source}; ") }
    }

    /// Rearranges the top of the stack for the dup and swap forms, through temporaries so no value is overwritten early.
    fn shuffle(&mut self, op: &Op, before: &Stack, after: &Stack) -> String {
        let taken = taken_by(op, before);
        let start = before.len() - taken;
        let mut text = String::from("{ ");
        for depth in start..before.len() {
            let kind = before[depth];
            let name = self.stack(depth, kind);
            let _ = write!(text, "let t{depth} = {name}{}; ", if kind == K::A { ".clone()" } else { "" });
        }
        for (offset, source) in shuffle_sources(taken, after.len() - start).iter().enumerate() {
            let depth = start + offset;
            let kind = after[depth];
            let name = self.stack(depth, kind);
            let _ = write!(text, "{name} = t{}{}; ", start + source, if kind == K::A { ".clone()" } else { "" });
        }
        text.push('}');
        text
    }

    fn count_field(&mut self, member: &MemberRef) {
        if self.method.batch.class(&member.owner).is_some() {
            return;
        }
        self.method.stats.fields_external += 1;
        let known = matches!(
            (member.owner.as_str(), member.name.as_str()),
            ("net/minecraft/server/network/ServerGamePacketListenerImpl", "player")
                | ("net/minecraft/server/level/ServerPlayer", "connection" | "server")
                | ("net/minecraft/world/entity/player/Player", "inventory")
                | ("net/minecraft/world/phys/Vec3", "x" | "y" | "z")
        ) || self.method.mixin_targets.get(&member.owner).is_some_and(|fields| fields.contains(&member.name));
        if known {
            self.method.stats.fields_bridged += 1;
        } else {
            *self.method.stats.unbridged_fields.entry(format!("{}.{}", member.owner, member.name)).or_default() += 1;
        }
    }

    fn arguments(&mut self, stack: &Stack, count: usize) -> Vec<String> {
        let depth = stack.len();
        (depth - count..depth).map(|slot| {
            let kind = stack[slot];
            let name = self.stack(slot, kind);
            wrap_value(&name, kind)
        }).collect()
    }

    fn classify_call(&mut self, kind: Invoke, member: &MemberRef) -> Option<String> {
        let batch = self.method.batch;
        if let Some((class, index)) = batch.resolve_method(&member.owner, &member.name, &member.descriptor) {
            self.method.stats.calls_internal += 1;
            let direct = matches!(kind, Invoke::Static | Invoke::Special) && !self.method.woven_classes.contains(&class);
            return direct.then(|| format!("{}::m{index}", batch.class_path(&class).unwrap_or_default()));
        }
        // A method declared (abstract) by the mod's own interfaces or classes resolves at run time.
        if batch.class(&member.owner).is_some_and(|class| class.methods.iter().any(|method| method.name == member.name && method.descriptor == member.descriptor)) {
            self.method.stats.calls_internal += 1;
            return None;
        }
        // A call through `Object` to a method Object does not have: javac's erasure of a generic receiver, resolved
        // against the real object at run time.
        if member.owner == "java/lang/Object" && !matches!(member.name.as_str(), "toString" | "equals" | "hashCode" | "getClass" | "clone" | "notify" | "notifyAll" | "wait" | "<init>" | "finalize") {
            self.method.stats.calls_internal += 1;
            return None;
        }
        self.method.stats.calls_external += 1;
        let owner = if batch.class(&member.owner).is_some() { batch.outside_ancestor(&member.owner) } else { member.owner.clone() };
        // Every type outside the batch that the owner extends or implements, through the batch's own classes and
        // interfaces (a fastutil IntIterator is a java.util.Iterator two interfaces up).
        let mut interfaces: Vec<String> = Vec::new();
        let mut pending = vec![member.owner.clone()];
        let mut seen = HashSet::new();
        while let Some(class) = pending.pop() {
            if !seen.insert(class.clone()) {
                continue;
            }
            match batch.class(&class) {
                Some(found) => {
                    pending.extend(found.super_name.iter().cloned());
                    pending.extend(found.interfaces.iter().cloned());
                }
                None => interfaces.push(class),
            }
        }
        if bridged(&owner, &member.name, &member.descriptor) || interfaces.iter().any(|interface| bridged(interface, &member.name, &member.descriptor)) || self.method.mixin_targets.contains_key(&member.owner) {
            self.method.stats.calls_bridged += 1;
        } else if batch.class(&member.owner).is_some() && batch.implemented_at_or_below(&member.owner, &member.name, &member.descriptor) {
            // An outside interface's method that the batch's own subclasses implement: virtual dispatch finds them.
            self.method.stats.calls_external -= 1;
            self.method.stats.calls_internal += 1;
        } else {
            *self.method.stats.unbridged.entry(format!("{owner}.{}{}", member.name, member.descriptor)).or_default() += 1;
        }
        None
    }

    fn invoke_code(&mut self, at: usize, kind: Invoke, member: &MemberRef, stack: &Stack) -> Result<String, String> {
        let pc = self.insns[at].pc;
        let parameters = analyze::parameters(&member.descriptor);
        let count = parameters.len() + usize::from(kind != Invoke::Static);
        let base = stack.len() - count;
        let arguments = self.arguments(stack, count);
        let result = analyze::returns(&member.descriptor);
        let direct = self.classify_call(kind, member);
        let call_kind = match kind {
            Invoke::Static => "Call::Static",
            Invoke::Special => "Call::Special",
            Invoke::Virtual => "Call::Virtual",
            Invoke::Interface => "Call::Interface",
        };
        let original = match (&direct, kind) {
            (Some(path), Invoke::Static) => {
                let owner = self.method.batch.resolve_method(&member.owner, &member.name, &member.descriptor).map(|(class, _)| class).unwrap_or_default();
                format!("rt.init_at({}, {}).and_then(|()| rt.enter({path}, &[ARGS]))", next_site(), rust_string(&owner))
            }
            (Some(path), _) => format!("rt.enter({path}, &[ARGS])"),
            _ if kind == Invoke::Virtual && member.name == "initCache" && member.descriptor == "()V" && STATE_CLASSES.contains(&member.owner.as_str()) => "rt.defer_state_cache(&[ARGS])".to_owned(),
            (None, Invoke::Virtual | Invoke::Interface) => format!("rt.invoke_at({}, {call_kind}, {}, {}, {}, &[ARGS])", next_site(), rust_string(&member.owner), rust_string(&member.name), rust_string(&member.descriptor)),
            (None, _) => format!("rt.invoke({call_kind}, {}, {}, {}, &[ARGS])", rust_string(&member.owner), rust_string(&member.name), rust_string(&member.descriptor)),
        };
        // Mixin injectors aimed at this call.
        let ordinal_count = {
            let mut matching = Vec::new();
            for (index, woven) in self.method.woven.iter().enumerate() {
                if woven.at.point == Point::Invoke && matches_invoke(&woven.at.target, member) {
                    matching.push(index);
                }
            }
            matching
        };
        let mut before_code = String::new();
        let mut after_code = String::new();
        let mut modify_result: Vec<(String, String)> = Vec::new();
        let mut args_list = arguments.clone();
        let mut replaced: Option<String> = None;
        let mut condition: Option<String> = None;
        for index in ordinal_count {
            let seen = self.invoke_counts.entry(index).or_insert(0);
            let ordinal = *seen;
            *seen += 1;
            let woven = &self.method.woven[index];
            if woven.at.ordinal >= 0 && woven.at.ordinal != ordinal {
                continue;
            }
            let this = if woven.handler_static || self.method.member.is_static() { String::new() } else { "Value::R(l0a.clone()), ".to_owned() };
            let path = woven.handler_path.clone();
            let label = woven.label.clone();
            match woven.kind {
                InjectorKind::Inject => {
                    let arguments = self.injector_arguments(&self.method.woven[index], "info");
                    let woven = &self.method.woven[index];
                    let early = self.early_return("info");
                    let code = format!("{{ let info = calcite_modkit::mixin::callback({}, {}, None); rt.enter({path}, {arguments})?; {early} }} ", woven.cancellable, self.returnable);
                    if woven.at.shift > 0 {
                        after_code.push_str(&code);
                    } else {
                        before_code.push_str(&code);
                    }
                }
                InjectorKind::Redirect => {
                    replaced = Some(format!("rt.enter({path}, &[{this}ARGS])"));
                }
                InjectorKind::WrapOperation => {
                    let operation = format!(
                        "Value::of(Obj::mc(calcite_modkit::mc::Mc::Operation {{ owner: {}, name: {}, descriptor: {}, call: {call_kind} }}))",
                        rust_string(&member.owner),
                        rust_string(&member.name),
                        rust_string(&member.descriptor)
                    );
                    replaced = Some(format!("rt.enter({path}, &[{this}ARGS, {operation}])"));
                }
                InjectorKind::WrapWithCondition => {
                    condition = Some(format!("rt.enter({path}, &[{this}ARGS])"));
                }
                InjectorKind::ModifyArg => {
                    let handler_parameters = calcite_modkit::descriptor::parameters(&self.method.woven[index].handler_descriptor);
                    let receiver = usize::from(kind != Invoke::Static);
                    let target_index = if woven.index >= 0 {
                        usize::try_from(woven.index).unwrap_or(0)
                    } else {
                        let wanted = handler_parameters.first().and_then(|parameter| K::of_descriptor(parameter));
                        parameters.iter().position(|parameter| Some(*parameter) == wanted).unwrap_or(0)
                    };
                    if let Some(slot) = args_list.get(target_index + receiver).cloned() {
                        let argument_kind = parameters.get(target_index).copied().unwrap_or(K::A);
                        let passed = if handler_parameters.len() > 1 { args_list[receiver..].join(", ") } else { slot.clone() };
                        let temporary = format!("modified{index}");
                        let _ = write!(before_code, "let {temporary} = rt.enter({path}, &[{this}{passed}])?; ");
                        args_list[target_index + receiver] = calcite_conform(&temporary, argument_kind);
                    }
                }
                InjectorKind::ModifyExpressionValue => modify_result.push((path, this)),
                _ => continue,
            }
            *self.method.applied.entry(label).or_default() += 1;
        }
        let mut call = replaced.unwrap_or(original).replace("ARGS", &args_list.join(", "));
        let mut text = before_code;
        let value = self.fallible(&call, pc);
        call = value;
        match (result, &condition) {
            (_, Some(condition)) => {
                let condition = self.fallible(&condition.replace("ARGS", &args_list.join(", ")), pc);
                let _ = write!(text, "if {condition}.z() {{ {call}; }}");
            }
            (Some(kind), None) => {
                let target = self.stack(base, kind);
                let _ = write!(text, "{target} = {call}{};", access(kind));
                for (path, this) in &modify_result {
                    let modified = self.fallible(&format!("rt.enter({path}, &[{this}{}])", wrap_value(&target, kind)), pc);
                    let _ = write!(text, " {target} = {modified}{};", access(kind));
                }
            }
            (None, None) => {
                let _ = write!(text, "{call};");
            }
        }
        text.push_str(&after_code);
        Ok(text)
    }

    fn dynamic_code(&mut self, pc: u32, bootstrap: usize, name: &str, descriptor: &str, stack: &Stack) -> Result<String, String> {
        let class = self.method.class;
        let bootstrap = class.bootstraps.get(bootstrap).ok_or("missing bootstrap method")?.clone();
        let parameters = analyze::parameters(descriptor);
        let base = stack.len() - parameters.len();
        let result = analyze::returns(descriptor);
        let factory = format!("{}.{}", bootstrap.method.member.owner, bootstrap.method.member.name);
        let captured = self.arguments(stack, parameters.len());
        match factory.as_str() {
            "java/lang/invoke/LambdaMetafactory.metafactory" | "java/lang/invoke/LambdaMetafactory.altMetafactory" => {
                let erased = match bootstrap.args.first() {
                    Some(Constant::MethodType(descriptor)) => descriptor.clone(),
                    _ => return Err("lambda without a method type".to_owned()),
                };
                let Some(Constant::Handle(handle)) = bootstrap.args.get(1) else {
                    return Err("lambda without an implementation".to_owned());
                };
                let interface = calcite_modkit::descriptor::class_of(calcite_modkit::descriptor::return_type(descriptor)).to_owned();
                let member = self.member(&handle.member);
                let target = match handle.kind {
                    8 => format!("Target::Construct {{ owner: {}, descriptor: {} }}", rust_string(&member.owner), rust_string(&member.descriptor)),
                    6 | 7 if self.method.batch.resolve_method(&member.owner, &member.name, &member.descriptor).is_some() => {
                        let (owner, index) = self.method.batch.resolve_method(&member.owner, &member.name, &member.descriptor).unwrap_or_default();
                        if self.method.woven_classes.contains(&owner) {
                            let call = if handle.kind == 6 { "Call::Static" } else { "Call::Special" };
                            format!("Target::Outside {{ call: {call}, owner: {}, name: {}, descriptor: {} }}", rust_string(&member.owner), rust_string(&member.name), rust_string(&member.descriptor))
                        } else {
                            let path = format!("{}::m{index}", self.method.batch.class_path(&owner).unwrap_or_default());
                            format!("Target::Mod {{ code: {path}, descriptor: {}, is_static: {} }}", rust_string(&member.descriptor), handle.kind == 6)
                        }
                    }
                    kind => {
                        let invoke = match kind {
                            6 => Invoke::Static,
                            7 => Invoke::Special,
                            9 => Invoke::Interface,
                            _ => Invoke::Virtual,
                        };
                        let _ = self.classify_call(invoke, &member);
                        let call = match invoke {
                            Invoke::Static => "Call::Static",
                            Invoke::Special => "Call::Special",
                            Invoke::Interface => "Call::Interface",
                            Invoke::Virtual => "Call::Virtual",
                        };
                        format!("Target::Outside {{ call: {call}, owner: {}, name: {}, descriptor: {} }}", rust_string(&member.owner), rust_string(&member.name), rust_string(&member.descriptor))
                    }
                };
                let target_slot = self.stack(base, K::A);
                Ok(format!("{target_slot} = rt.make_lambda({}, {}, {}, {target}, vec![{}]);", rust_string(&interface), rust_string(name), rust_string(&erased), captured.join(", ")))
            }
            "java/lang/invoke/StringConcatFactory.makeConcatWithConstants" | "java/lang/invoke/StringConcatFactory.makeConcat" => {
                let recipe = match bootstrap.args.first() {
                    Some(Constant::Str(recipe)) if factory.ends_with("Constants") => recipe.clone(),
                    _ => "\u{1}".repeat(parameters.len()),
                };
                let constants: Vec<String> = bootstrap.args.iter().skip(1).map(|constant| match constant {
                    Constant::Str(text) => rust_string(text),
                    Constant::Int(value) => rust_string(&value.to_string()),
                    other => rust_string(&format!("{other:?}")),
                }).collect();
                let kinds: Vec<u8> = calcite_modkit::descriptor::parameters(descriptor).iter().map(|parameter| parameter.as_bytes()[0]).collect();
                let parts: Vec<String> = kinds.iter().zip(&captured).map(|(kind, value)| format!("(b'{}', {value})", char::from(*kind))).collect();
                let concat = self.fallible(&format!("rt.concat({}, &[{}], &[{}])", rust_string(&recipe), constants.join(", "), parts.join(", ")), pc);
                Ok(format!("{} = {concat};", self.stack(base, K::A)))
            }
            "java/lang/runtime/ObjectMethods.bootstrap" => {
                let fields: Vec<String> = bootstrap.args.iter().skip(2).filter_map(|constant| match constant {
                    Constant::Handle(handle) => Some(handle.member.name.clone()),
                    _ => None,
                }).collect();
                let fields_list: Vec<String> = fields.iter().map(|field| rust_string(field)).collect();
                let call = self.fallible(&format!("calcite_modkit::jdk::record_method(rt, {}, &[{}], &[{}])", rust_string(name), fields_list.join(", "), captured.join(", ")), pc);
                match result {
                    Some(kind) => Ok(format!("{} = {call}{};", self.stack(base, kind), access(kind))),
                    None => Ok(format!("{call};")),
                }
            }
            "java/lang/runtime/SwitchBootstraps.typeSwitch" | "java/lang/runtime/SwitchBootstraps.enumSwitch" => {
                let labels: Vec<String> = bootstrap.args.iter().map(|constant| match constant {
                    Constant::Class(name) => format!("calcite_modkit::jdk::Label::Class({})", rust_string(name)),
                    Constant::Str(text) => format!("calcite_modkit::jdk::Label::Text({})", rust_string(text)),
                    Constant::Int(value) => format!("calcite_modkit::jdk::Label::Int({value})"),
                    _ => "calcite_modkit::jdk::Label::Other".to_owned(),
                }).collect();
                let call = self.fallible(&format!("calcite_modkit::jdk::type_switch(rt, &[{}], &[{}])", labels.join(", "), captured.join(", ")), pc);
                Ok(format!("{} = {call};", self.stack(base, K::I)))
            }
            _ => {
                *self.method.stats.dynamic_unsupported.entry(factory.clone()).or_default() += 1;
                let error = self.fallible(&format!("Err::<Value, Thrown>(rt.unsupported({}))", rust_string(&format!("invokedynamic {factory}"))), pc);
                Ok(match result {
                    Some(kind) => format!("{} = {error}{};", self.stack(base, kind), access(kind)),
                    None => format!("{error};"),
                })
            }
        }
    }
}

fn calcite_conform(name: &str, kind: K) -> String {
    let wanted = match kind {
        K::I => 'I',
        K::J => 'J',
        K::F => 'F',
        K::D => 'D',
        K::A => 'L',
    };
    format!("calcite_modkit::rt::conform(b'{wanted}', &{name})")
}

fn constant_matches(wanted: Option<&crate::classfile::AnnotationValue>, value: &crate::classfile::AnnotationValue) -> bool {
    use crate::classfile::AnnotationValue as A;
    let Some(A::Annotation(constant)) = wanted.and_then(|value| value.items().into_iter().next()) else {
        return false;
    };
    match value {
        A::Int(value) => constant.get("intValue").and_then(A::as_int) == Some(*value),
        A::Long(value) => matches!(constant.get("longValue"), Some(A::Long(wanted)) if wanted == value),
        A::Float(value) => matches!(constant.get("floatValue"), Some(A::Float(wanted)) if wanted == value),
        A::Double(value) => matches!(constant.get("doubleValue"), Some(A::Double(wanted)) if wanted == value),
        A::Str(value) => constant.get("stringValue").and_then(A::as_str) == Some(value.as_str()),
        _ => false,
    }
}

/// How many entries a dup or swap form takes off the stack.
fn taken_by(op: &Op, before: &Stack) -> usize {
    let wide = |offset: usize| before.len().checked_sub(1 + offset).is_some_and(|at| before[at].wide());
    match op {
        Op::Swap => 2,
        Op::Dup2 => if wide(0) { 1 } else { 2 },
        Op::DupX2 => if wide(1) { 2 } else { 3 },
        Op::Dup2X1 => if wide(0) { 2 } else { 3 },
        Op::Dup2X2 => match (wide(0), wide(1), wide(2)) {
            (true, true, _) => 2,
            (true, false, _) | (false, _, true) => 3,
            _ => 4,
        },
        _ => 1,
    }
}

/// For each entry a dup or swap form leaves, the offset of the taken entry it copies.
fn shuffle_sources(taken: usize, produced: usize) -> Vec<usize> {
    match (taken, produced) {
        (2, 2) => vec![1, 0],
        (2, 4) => vec![0, 1, 0, 1],
        (1, 2) => vec![0, 0],
        (2, 3) => vec![1, 0, 1],
        (3, 4) => vec![2, 0, 1, 2],
        (3, 5) => vec![1, 2, 0, 1, 2],
        (4, 6) => vec![2, 3, 0, 1, 2, 3],
        _ => (0..produced).map(|offset| offset.min(taken.saturating_sub(1))).collect(),
    }
}

/// Whether the bridge answers a call, looking through the supertypes it knows.
pub fn bridged(owner: &str, name: &str, descriptor: &str) -> bool {
    // Functional interfaces are implemented by lambdas, which the runtime calls directly.
    if owner.starts_with("java/util/function/") || matches!(owner, "java/lang/Runnable" | "java/util/concurrent/Callable" | "java/lang/AutoCloseable" | "java/lang/Comparable" | "java/lang/Iterable") {
        return true;
    }
    let mut pending = vec![owner.to_owned()];
    let mut seen = HashSet::new();
    while let Some(class) = pending.pop() {
        if !seen.insert(class.clone()) {
            continue;
        }
        if calcite_modkit::mc::lookup(&class, name, descriptor).is_some() || calcite_modkit::inherit::method(&class, name, descriptor).is_some() {
            return true;
        }
        pending.extend(calcite_modkit::jdk::supertypes(&class).iter().chain(calcite_modkit::mc::supertypes(&class)).map(|name| (*name).to_owned()));
    }
    calcite_modkit::mc::lookup("java/lang/Object", name, descriptor).is_some()
}

/// Vanilla's block state classes, whose `initCache` the converted game defers (see `Rt::state_field`).
const STATE_CLASSES: [&str; 2] = ["net/minecraft/world/level/block/state/BlockBehaviour$BlockStateBase", "net/minecraft/world/level/block/state/BlockState"];

/// The fields `BlockStateBase.initCache` fills.
fn is_state_cache_field(owner: &str, name: &str) -> bool {
    STATE_CLASSES.contains(&owner)
        && matches!(name, "fluidState" | "isRandomlyTicking" | "cache" | "legacySolid" | "occlusionShape" | "solidRender" | "occlusionShapesByFace" | "propagatesSkylightDown" | "lightDampening")
}

/// The number of the next call or field site, under which the runtime keeps what the site found (`Rt::invoke_at`).
fn next_site() -> usize {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
