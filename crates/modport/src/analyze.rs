//! Works out the operand stack at every instruction: how deep it is and the kind of each entry.
//!
//! This is the JVM verifier's type inference cut down to what translation needs. Locals need no inference: a load of
//! kind K from slot n reads the variable a store of kind K to slot n wrote, which the verifier already guarantees.

use std::collections::HashMap;

use crate::bytecode::{Insn, K, Op};
use crate::classfile::{Constant, ExceptionHandler};

pub type Stack = Vec<K>;

pub struct Flow {
    /// The stack before each instruction, or `None` for unreachable code.
    pub before: Vec<Option<Stack>>,
    pub index_of: HashMap<u32, usize>,
}

fn pop(stack: &mut Stack) -> Result<K, String> {
    stack.pop().ok_or_else(|| "operand stack underflow".to_owned())
}

fn pop_n(stack: &mut Stack, count: usize) -> Result<Vec<K>, String> {
    if stack.len() < count {
        return Err("operand stack underflow".to_owned());
    }
    Ok(stack.split_off(stack.len() - count))
}

pub fn parameters(descriptor: &str) -> Vec<K> {
    calcite_modkit::descriptor::parameters(descriptor).iter().filter_map(|parameter| K::of_descriptor(parameter)).collect()
}

pub fn returns(descriptor: &str) -> Option<K> {
    K::of_descriptor(calcite_modkit::descriptor::return_type(descriptor))
}

/// The stack after an instruction runs.
pub fn effect(op: &Op, mut stack: Stack) -> Result<Stack, String> {
    match op {
        Op::Nop | Op::Iinc(..) | Op::Goto(_) | Op::Narrow(_) | Op::Neg(_) | Op::CheckCast(_) => {}
        Op::Int(_) => stack.push(K::I),
        Op::Long(_) => stack.push(K::J),
        Op::Float(_) => stack.push(K::F),
        Op::Double(_) => stack.push(K::D),
        Op::Null | Op::New(_) => stack.push(K::A),
        Op::Ldc(constant) => stack.push(match constant {
            Constant::Int(_) => K::I,
            Constant::Float(_) => K::F,
            Constant::Long(_) => K::J,
            Constant::Double(_) => K::D,
            _ => K::A,
        }),
        Op::Load(kind, _) => stack.push(*kind),
        Op::Store(..) | Op::Pop | Op::If(..) | Op::IfNull(..) | Op::TableSwitch { .. } | Op::LookupSwitch { .. } | Op::PutStatic(_) | Op::AThrow | Op::MonitorEnter | Op::MonitorExit => {
            pop(&mut stack)?;
        }
        Op::ArrayLoad(kind) => {
            pop_n(&mut stack, 2)?;
            stack.push(match kind {
                b'J' => K::J,
                b'F' => K::F,
                b'D' => K::D,
                b'A' => K::A,
                _ => K::I,
            });
        }
        Op::ArrayStore(_) => {
            pop_n(&mut stack, 3)?;
        }
        Op::Pop2 => {
            if !pop(&mut stack)?.wide() {
                pop(&mut stack)?;
            }
        }
        Op::Dup => {
            let top = *stack.last().ok_or("operand stack underflow")?;
            stack.push(top);
        }
        Op::DupX1 => {
            let values = pop_n(&mut stack, 2)?;
            stack.extend([values[1], values[0], values[1]]);
        }
        Op::DupX2 => {
            let top = pop(&mut stack)?;
            let second = pop(&mut stack)?;
            if second.wide() {
                stack.extend([top, second, top]);
            } else {
                let third = pop(&mut stack)?;
                stack.extend([top, third, second, top]);
            }
        }
        Op::Dup2 => {
            let top = pop(&mut stack)?;
            if top.wide() {
                stack.extend([top, top]);
            } else {
                let second = pop(&mut stack)?;
                stack.extend([second, top, second, top]);
            }
        }
        Op::Dup2X1 => {
            let top = pop(&mut stack)?;
            if top.wide() {
                let second = pop(&mut stack)?;
                stack.extend([top, second, top]);
            } else {
                let second = pop(&mut stack)?;
                let third = pop(&mut stack)?;
                stack.extend([second, top, third, second, top]);
            }
        }
        Op::Dup2X2 => {
            let v1 = pop(&mut stack)?;
            if v1.wide() {
                let v2 = pop(&mut stack)?;
                if v2.wide() {
                    stack.extend([v1, v2, v1]);
                } else {
                    let v3 = pop(&mut stack)?;
                    stack.extend([v1, v3, v2, v1]);
                }
            } else {
                let v2 = pop(&mut stack)?;
                let v3 = pop(&mut stack)?;
                if v3.wide() {
                    stack.extend([v2, v1, v3, v2, v1]);
                } else {
                    let v4 = pop(&mut stack)?;
                    stack.extend([v2, v1, v4, v3, v2, v1]);
                }
            }
        }
        Op::Swap => {
            let values = pop_n(&mut stack, 2)?;
            stack.extend([values[1], values[0]]);
        }
        Op::Arith(kind, _) => {
            pop_n(&mut stack, 2)?;
            stack.push(*kind);
        }
        Op::Convert(_, to) => {
            pop(&mut stack)?;
            stack.push(*to);
        }
        Op::Lcmp | Op::Fcmp(_) | Op::Dcmp(_) => {
            pop_n(&mut stack, 2)?;
            stack.push(K::I);
        }
        Op::IfCmp(..) | Op::IfRef(..) | Op::PutField(_) => {
            pop_n(&mut stack, 2)?;
        }
        Op::Jsr(_) | Op::Ret(_) => return Err("jsr/ret subroutines (pre-Java 7 finally blocks) are not supported".to_owned()),
        Op::Return(kind) => {
            if kind.is_some() {
                pop(&mut stack)?;
            }
        }
        Op::GetStatic(member) => stack.push(K::of_descriptor(&member.descriptor).ok_or("void field")?),
        Op::GetField(member) => {
            pop(&mut stack)?;
            stack.push(K::of_descriptor(&member.descriptor).ok_or("void field")?);
        }
        Op::Invoke(kind, member) => {
            let count = parameters(&member.descriptor).len() + usize::from(*kind != crate::bytecode::Invoke::Static);
            pop_n(&mut stack, count)?;
            if let Some(result) = returns(&member.descriptor) {
                stack.push(result);
            }
        }
        Op::InvokeDynamic { descriptor, .. } => {
            pop_n(&mut stack, parameters(descriptor).len())?;
            if let Some(result) = returns(descriptor) {
                stack.push(result);
            }
        }
        Op::NewArray(_) | Op::ANewArray(_) => {
            pop(&mut stack)?;
            stack.push(K::A);
        }
        Op::MultiANewArray(_, dimensions) => {
            pop_n(&mut stack, usize::from(*dimensions))?;
            stack.push(K::A);
        }
        Op::ArrayLength | Op::InstanceOf(_) => {
            pop(&mut stack)?;
            stack.push(K::I);
        }
    }
    Ok(stack)
}

pub fn analyze(insns: &[Insn], handlers: &[ExceptionHandler]) -> Result<Flow, String> {
    let index_of: HashMap<u32, usize> = insns.iter().enumerate().map(|(index, insn)| (insn.pc, index)).collect();
    let mut before: Vec<Option<Stack>> = vec![None; insns.len()];
    let mut pending: Vec<usize> = Vec::new();
    let merge = |index: usize, stack: Stack, before: &mut Vec<Option<Stack>>, pending: &mut Vec<usize>| -> Result<(), String> {
        match &before[index] {
            Some(existing) if *existing == stack => Ok(()),
            Some(existing) => Err(format!("stack mismatch at pc {}: {existing:?} vs {stack:?}", insns[index].pc)),
            None => {
                before[index] = Some(stack);
                pending.push(index);
                Ok(())
            }
        }
    };
    if insns.is_empty() {
        return Ok(Flow { before, index_of });
    }
    merge(0, Vec::new(), &mut before, &mut pending)?;
    loop {
        while let Some(index) = pending.pop() {
            let insn = &insns[index];
            let stack = before[index].clone().unwrap_or_default();
            let after = effect(&insn.op, stack).map_err(|error| format!("{error} at pc {}", insn.pc))?;
            for target in insn.op.targets() {
                let target = *index_of.get(&target).ok_or_else(|| format!("jump to {target} is not an instruction"))?;
                merge(target, after.clone(), &mut before, &mut pending)?;
            }
            if !insn.op.ends_flow() && index + 1 < insns.len() {
                merge(index + 1, after, &mut before, &mut pending)?;
            }
        }
        // Handlers are reachable when any instruction they cover is.
        let mut added = false;
        for handler in handlers {
            let covered = insns.iter().enumerate().any(|(index, insn)| insn.pc >= handler.start && insn.pc < handler.end && before[index].is_some());
            if !covered {
                continue;
            }
            let target = *index_of.get(&handler.handler).ok_or("handler is not an instruction")?;
            if before[target].is_none() {
                merge(target, vec![K::A], &mut before, &mut pending)?;
                added = true;
            }
        }
        if !added {
            break;
        }
    }
    Ok(Flow { before, index_of })
}
