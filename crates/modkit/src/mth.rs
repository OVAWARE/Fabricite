//! `net.minecraft.util.Mth`: the game's math helpers, which are pure functions of their arguments.

use crate::jdk::{Native, boolean};
use crate::value::Value;

/// The argument kinds a descriptor takes, to pick the int, long, float or double overload.
fn kind(descriptor: &str) -> u8 {
    descriptor.as_bytes().get(1).copied().unwrap_or(b'I')
}

fn number(value: f64, descriptor: &str) -> Value {
    match descriptor.rsplit(')').next() {
        Some("I") => Value::I(value as i32),
        Some("J") => Value::J(value as i64),
        Some("F") => Value::F(value as f32),
        Some("Z") => Value::I(i32::from(value != 0.0)),
        _ => Value::D(value),
    }
}

fn arg(value: &Value) -> f64 {
    match value {
        Value::I(number) => f64::from(*number),
        Value::J(number) => *number as f64,
        Value::F(number) => f64::from(*number),
        Value::D(number) => *number,
        _ => 0.0,
    }
}

/// `Mth.sin`: vanilla reads a table of 65536 sines, so its answers are those of the nearest table angle.
pub fn sin(radians: f64) -> f32 {
    table_sine(((radians * 10430.378350470453) as i64 & 65535) as i32)
}

/// `Mth.cos`: the same table, a quarter turn on.
pub fn cos(radians: f64) -> f32 {
    table_sine(((radians * 10430.378350470453 + 16384.0) as i64 & 65535) as i32)
}

fn table_sine(index: i32) -> f32 {
    (f64::from(index) / 10430.378350470453).sin() as f32
}

fn wrap_degrees(degrees: f64) -> f64 {
    let wrapped = degrees % 360.0;
    if wrapped >= 180.0 {
        wrapped - 360.0
    } else if wrapped < -180.0 {
        wrapped + 360.0
    } else {
        wrapped
    }
}

pub fn method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "clamp" => |_, descriptor, args| {
            Ok(match kind(descriptor) {
                b'I' => Value::I(args[0].i().max(args[1].i()).min(args[2].i())),
                b'J' => Value::J(args[0].j().max(args[1].j()).min(args[2].j())),
                // Floats: below the minimum gives the minimum, then the maximum caps (NaN stays NaN).
                b'F' => {
                    let (value, low, high) = (args[0].f(), args[1].f(), args[2].f());
                    Value::F(if value < low { low } else { value.min(high) })
                }
                _ => {
                    let (value, low, high) = (args[0].d(), args[1].d(), args[2].d());
                    Value::D(if value < low { low } else { value.min(high) })
                }
            })
        },
        "floor" | "lfloor" => |_, descriptor, args| Ok(number(arg(&args[0]).floor(), descriptor)),
        "ceil" | "lceil" => |_, descriptor, args| Ok(number(arg(&args[0]).ceil(), descriptor)),
        "abs" => |_, descriptor, args| Ok(number(arg(&args[0]).abs(), descriptor)),
        "sqrt" => |_, descriptor, args| Ok(number(arg(&args[0]).sqrt(), descriptor)),
        "square" => |_, descriptor, args| Ok(number(arg(&args[0]) * arg(&args[0]), descriptor)),
        "lerp" => |_, descriptor, args| Ok(number(arg(&args[1]) + arg(&args[0]) * (arg(&args[2]) - arg(&args[1])), descriptor)),
        "lerpInt" => |_, _, args| Ok(Value::I(args[1].i() + (args[0].f() * (args[2].i() - args[1].i()) as f32).floor() as i32)),
        "inverseLerp" => |_, descriptor, args| Ok(number((arg(&args[0]) - arg(&args[1])) / (arg(&args[2]) - arg(&args[1])), descriptor)),
        "frac" => |_, descriptor, args| Ok(number(arg(&args[0]) - arg(&args[0]).floor(), descriptor)),
        "sign" => |_, descriptor, args| Ok(number(arg(&args[0]).signum() * f64::from(u8::from(arg(&args[0]) != 0.0)), descriptor)),
        "positiveModulo" => |_, descriptor, args| Ok(match kind(descriptor) {
            b'I' => Value::I(args[0].i().rem_euclid(args[1].i().max(1))),
            _ => number(arg(&args[0]).rem_euclid(arg(&args[1])), descriptor),
        }),
        "floorDiv" => |_, _, args| Ok(Value::I(args[0].i().div_euclid(args[1].i().max(1)))),
        "wrapDegrees" => |_, descriptor, args| Ok(number(wrap_degrees(arg(&args[0])), descriptor)),
        "degreesDifference" => |_, descriptor, args| Ok(number(wrap_degrees(arg(&args[1]) - arg(&args[0])), descriptor)),
        "degreesDifferenceAbs" => |_, descriptor, args| Ok(number(wrap_degrees(arg(&args[1]) - arg(&args[0])).abs(), descriptor)),
        "equal" => |_, _, args| Ok(boolean((arg(&args[1]) - arg(&args[0])).abs() < 1.0e-5)),
        "absMax" => |_, descriptor, args| Ok(number(arg(&args[0]).abs().max(arg(&args[1]).abs()), descriptor)),
        "smallestEncompassingPowerOfTwo" => |_, _, args| Ok(Value::I((args[0].i().max(1) as u32).next_power_of_two() as i32)),
        "isPowerOfTwo" => |_, _, args| Ok(boolean(args[0].i() != 0 && args[0].i() & (args[0].i() - 1) == 0)),
        "ceillog2" => |_, _, args| Ok(Value::I((args[0].i().max(1) as u32).next_power_of_two().trailing_zeros() as i32)),
        "log2" => |_, _, args| Ok(Value::I(31 - (args[0].i().max(1) as u32).leading_zeros() as i32)),
        "sin" => |_, _, args| Ok(Value::F(sin(arg(&args[0])))),
        "cos" => |_, _, args| Ok(Value::F(cos(arg(&args[0])))),
        "atan2" => |_, _, args| Ok(Value::D(args[0].d().atan2(args[1].d()))),
        "length" => |_, descriptor, args| Ok(number(args.iter().map(|value| arg(value) * arg(value)).sum::<f64>().sqrt(), descriptor)),
        "lengthSquared" => |_, descriptor, args| Ok(number(args.iter().map(|value| arg(value) * arg(value)).sum::<f64>(), descriptor)),
        "roundToward" => |_, _, args| Ok(Value::I(((args[0].i() + args[1].i() - 1) / args[1].i().max(1)) * args[1].i())),
        "quantize" => |_, _, args| Ok(Value::I(((args[0].d() / f64::from(args[1].i().max(1))).floor() * f64::from(args[1].i())) as i32)),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}
