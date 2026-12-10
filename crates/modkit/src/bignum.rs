//! `java.math.BigInteger` and `BigDecimal`, as 128-bit integers (a decimal is an unscaled integer and a scale).
//! Values beyond 128 bits throw an `ArithmeticException` saying so; mods use these for config numbers and JSON.

use crate::class::JResult;
use crate::jdk::{Native, arg_str, boolean, string};
use crate::rt::Rt;
use crate::value::{Kind, Obj, Value};

fn too_big(rt: &Rt<'_>) -> crate::rt::Thrown {
    rt.throwable("java/lang/ArithmeticException", Some("Calcite keeps big numbers in 128 bits; this one is larger".to_owned()))
}

fn big_int(rt: &Rt<'_>, value: &Value) -> JResult<i128> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let found = match &*obj.borrow() {
        Kind::BigInt(value) => Some(*value),
        Kind::Decimal(unscaled, 0) => Some(*unscaled),
        _ => None,
    };
    found.ok_or_else(|| rt.throwable("java/lang/ClassCastException", Some("not a BigInteger".to_owned())))
}

fn decimal(rt: &Rt<'_>, value: &Value) -> JResult<(i128, i32)> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let found = match &*obj.borrow() {
        Kind::Decimal(unscaled, scale) => Some((*unscaled, *scale)),
        Kind::BigInt(value) => Some((*value, 0)),
        _ => None,
    };
    found.ok_or_else(|| rt.throwable("java/lang/ClassCastException", Some("not a BigDecimal".to_owned())))
}

fn int_value(value: i128) -> Value {
    Value::of(Obj::new(Kind::BigInt(value)))
}

fn decimal_value(unscaled: i128, scale: i32) -> Value {
    Value::of(Obj::new(Kind::Decimal(unscaled, scale)))
}

/// `BigInteger.hashCode`: over the magnitude's 32-bit words, most significant first, times the sign.
pub fn int_hash(value: i128) -> i32 {
    let magnitude = value.unsigned_abs();
    let mut words: Vec<u32> = (0..4).rev().map(|index| (magnitude >> (index * 32)) as u32).collect();
    while words.first() == Some(&0) {
        words.remove(0);
    }
    let hash = words.iter().fold(0i32, |hash, word| hash.wrapping_mul(31).wrapping_add(*word as i32));
    hash.wrapping_mul(value.signum() as i32)
}

pub fn decimal_hash(unscaled: i128, scale: i32) -> i32 {
    int_hash(unscaled).wrapping_mul(31).wrapping_add(scale)
}

/// Parses Java's decimal syntax: an optional sign, digits with an optional point, an optional exponent.
pub fn parse_decimal(text: &str) -> Option<(i128, i32)> {
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], text[at + 1..].parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (negative, digits) = match mantissa.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, mantissa.strip_prefix('+').unwrap_or(mantissa)),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() || !whole.chars().chain(fraction.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let all = format!("{whole}{fraction}");
    let unscaled: i128 = if all.is_empty() { 0 } else { all.parse().ok()? };
    Some((if negative { -unscaled } else { unscaled }, fraction.len() as i32 - exponent))
}

fn digit_count(value: i128) -> i32 {
    value.unsigned_abs().to_string().len() as i32
}

/// `BigDecimal.toString`: plain unless the exponent is small, as Java decides.
pub fn decimal_text(unscaled: i128, scale: i32) -> String {
    let digits = unscaled.unsigned_abs().to_string();
    let sign = if unscaled < 0 { "-" } else { "" };
    let adjusted = -i64::from(scale) + digits.len() as i64 - 1;
    if scale == 0 {
        return format!("{sign}{digits}");
    }
    if scale > 0 && adjusted >= -6 {
        return format!("{sign}{}", plain(&digits, scale));
    }
    let coefficient = if digits.len() > 1 { format!("{}.{}", &digits[..1], &digits[1..]) } else { digits };
    format!("{sign}{coefficient}E{}{adjusted}", if adjusted >= 0 { "+" } else { "" })
}

fn plain(digits: &str, scale: i32) -> String {
    if scale <= 0 {
        return format!("{digits}{}", "0".repeat((-scale) as usize));
    }
    let scale = scale as usize;
    if digits.len() > scale {
        format!("{}.{}", &digits[..digits.len() - scale], &digits[digits.len() - scale..])
    } else {
        format!("0.{}{digits}", "0".repeat(scale - digits.len()))
    }
}

fn plain_text(unscaled: i128, scale: i32) -> String {
    format!("{}{}", if unscaled < 0 { "-" } else { "" }, plain(&unscaled.unsigned_abs().to_string(), scale))
}

fn pow10(exponent: u32) -> Option<i128> {
    10i128.checked_pow(exponent)
}

/// Both decimals at the larger scale.
fn aligned(rt: &Rt<'_>, left: (i128, i32), right: (i128, i32)) -> JResult<(i128, i128, i32)> {
    let scale = left.1.max(right.1);
    let lift = |(unscaled, own): (i128, i32)| pow10((scale - own) as u32).and_then(|factor| unscaled.checked_mul(factor));
    match (lift(left), lift(right)) {
        (Some(a), Some(b)) => Ok((a, b, scale)),
        _ => Err(too_big(rt)),
    }
}

/// The integer part (truncated) of a decimal.
fn truncate(unscaled: i128, scale: i32) -> Option<i128> {
    if scale <= 0 { pow10((-scale) as u32).and_then(|factor| unscaled.checked_mul(factor)) } else { Some(pow10(scale as u32).map_or(0, |factor| unscaled / factor)) }
}

fn has_fraction(unscaled: i128, scale: i32) -> bool {
    scale > 0 && pow10(scale as u32).is_none_or(|factor| unscaled % factor != 0)
}

fn to_f64(unscaled: i128, scale: i32) -> f64 {
    decimal_text(unscaled, scale).parse().unwrap_or(f64::NAN)
}

fn exact(rt: &Rt<'_>, args: &[Value], low: i128, high: i128) -> JResult<i128> {
    let (unscaled, scale) = decimal(rt, &args[0])?;
    if has_fraction(unscaled, scale) {
        return Err(rt.throwable("java/lang/ArithmeticException", Some("Rounding necessary".to_owned())));
    }
    let whole = truncate(unscaled, scale).ok_or_else(|| too_big(rt))?;
    if whole < low || whole > high {
        return Err(rt.throwable("java/lang/ArithmeticException", Some("Overflow".to_owned())));
    }
    Ok(whole)
}

/// `setScale(scale, RoundingMode)` (or a legacy rounding int): the modes by name.
fn rescale(rt: &mut Rt<'_>, unscaled: i128, scale: i32, wanted: i32, mode: &str) -> JResult<i128> {
    if wanted >= scale {
        return pow10((wanted - scale) as u32).and_then(|factor| unscaled.checked_mul(factor)).ok_or_else(|| too_big(rt));
    }
    let factor = pow10((scale - wanted) as u32).ok_or_else(|| too_big(rt))?;
    let (quotient, remainder) = (unscaled / factor, unscaled % factor);
    if remainder == 0 {
        return Ok(quotient);
    }
    let away = quotient + unscaled.signum();
    let twice = remainder.unsigned_abs() * 2;
    let half = factor.unsigned_abs();
    Ok(match mode {
        "UP" => away,
        "DOWN" => quotient,
        "CEILING" => if unscaled > 0 { away } else { quotient },
        "FLOOR" => if unscaled < 0 { away } else { quotient },
        "HALF_UP" => if twice >= half { away } else { quotient },
        "HALF_DOWN" => if twice > half { away } else { quotient },
        "HALF_EVEN" => if twice > half || (twice == half && quotient % 2 != 0) { away } else { quotient },
        _ => return Err(rt.throwable("java/lang/ArithmeticException", Some("Rounding necessary".to_owned()))),
    })
}

fn rounding_mode(rt: &mut Rt<'_>, value: &Value) -> String {
    match value {
        Value::I(mode) => ["UP", "DOWN", "CEILING", "FLOOR", "HALF_UP", "HALF_DOWN", "HALF_EVEN", "UNNECESSARY"].get(*mode as usize).copied().unwrap_or("UNNECESSARY").to_owned(),
        // A JDK enum constant is an opaque `java/math/RoundingMode.HALF_EVEN`.
        _ => value
            .r()
            .map(|obj| match &*obj.borrow() {
                Kind::Opaque(name) => name.rsplit('.').next().unwrap_or_default().to_owned(),
                _ => String::new(),
            })
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| value.r().map(|obj| crate::jdk::text_of(rt, &obj)).unwrap_or_default()),
    }
}

pub fn get_static(class: &str, field: &str) -> Option<Value> {
    Some(match (class, field) {
        ("java/math/BigInteger", "ZERO") => int_value(0),
        ("java/math/BigInteger", "ONE") => int_value(1),
        ("java/math/BigInteger", "TWO") => int_value(2),
        ("java/math/BigInteger", "TEN") => int_value(10),
        ("java/math/BigDecimal", "ZERO") => decimal_value(0, 0),
        ("java/math/BigDecimal", "ONE") => decimal_value(1, 0),
        ("java/math/BigDecimal", "TWO") => decimal_value(2, 0),
        ("java/math/BigDecimal", "TEN") => decimal_value(10, 0),
        _ => return None,
    })
}

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    match owner {
        "java/math/BigInteger" => integer_method(name, descriptor),
        "java/math/BigDecimal" => decimal_method(name, descriptor),
        _ => None,
    }
}

fn integer_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "(Ljava/lang/String;)V" | "(Ljava/lang/String;I)V") => |rt, descriptor, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            let radix = if descriptor == "(Ljava/lang/String;I)V" { args[2].i() as u32 } else { 10 };
            let parsed = i128::from_str_radix(text.strip_prefix('+').unwrap_or(&text), radix).map_err(|_| {
                if text.chars().all(|c| c.is_digit(radix) || c == '-' || c == '+') && !text.is_empty() { too_big(rt) } else { rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))) }
            })?;
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::BigInt(parsed));
            Ok(Value::Void)
        },
        ("valueOf", _) => |_, _, args| Ok(int_value(i128::from(args[0].j()))),
        ("add", _) => |rt, _, args| big_int(rt, &args[0])?.checked_add(big_int(rt, &args[1])?).map(int_value).ok_or_else(|| too_big(rt)),
        ("subtract", _) => |rt, _, args| big_int(rt, &args[0])?.checked_sub(big_int(rt, &args[1])?).map(int_value).ok_or_else(|| too_big(rt)),
        ("multiply", _) => |rt, _, args| big_int(rt, &args[0])?.checked_mul(big_int(rt, &args[1])?).map(int_value).ok_or_else(|| too_big(rt)),
        ("divide", _) => |rt, _, args| {
            let divisor = big_int(rt, &args[1])?;
            if divisor == 0 {
                return Err(rt.throwable("java/lang/ArithmeticException", Some("BigInteger divide by zero".to_owned())));
            }
            Ok(int_value(big_int(rt, &args[0])? / divisor))
        },
        ("remainder" | "mod", _) => |rt, _, args| {
            let divisor = big_int(rt, &args[1])?;
            if divisor == 0 {
                return Err(rt.throwable("java/lang/ArithmeticException", Some("BigInteger divide by zero".to_owned())));
            }
            Ok(int_value(big_int(rt, &args[0])? % divisor))
        },
        ("pow", _) => |rt, _, args| big_int(rt, &args[0])?.checked_pow(args[1].i().max(0) as u32).map(int_value).ok_or_else(|| too_big(rt)),
        ("negate", _) => |rt, _, args| Ok(int_value(-big_int(rt, &args[0])?)),
        ("abs", _) => |rt, _, args| Ok(int_value(big_int(rt, &args[0])?.abs())),
        ("signum", _) => |rt, _, args| Ok(Value::I(big_int(rt, &args[0])?.signum() as i32)),
        ("max", _) => |rt, _, args| Ok(int_value(big_int(rt, &args[0])?.max(big_int(rt, &args[1])?))),
        ("min", _) => |rt, _, args| Ok(int_value(big_int(rt, &args[0])?.min(big_int(rt, &args[1])?))),
        ("compareTo", _) => |rt, _, args| Ok(Value::I(big_int(rt, &args[0])?.cmp(&big_int(rt, &args[1])?) as i32)),
        ("equals", _) => |rt, _, args| {
            let other = args[1].r().and_then(|obj| match &*obj.borrow() {
                Kind::BigInt(value) => Some(*value),
                _ => None,
            });
            Ok(boolean(other == Some(big_int(rt, &args[0])?)))
        },
        ("hashCode", _) => |rt, _, args| Ok(Value::I(int_hash(big_int(rt, &args[0])?))),
        ("toString", "()Ljava/lang/String;") => |rt, _, args| Ok(string(big_int(rt, &args[0])?.to_string())),
        ("toString", "(I)Ljava/lang/String;") => |rt, _, args| {
            let value = big_int(rt, &args[0])?;
            let radix = args[1].i().clamp(2, 36) as u32;
            let mut magnitude = value.unsigned_abs();
            let mut digits = Vec::new();
            loop {
                digits.push(std::char::from_digit((magnitude % u128::from(radix)) as u32, radix).unwrap_or('0'));
                magnitude /= u128::from(radix);
                if magnitude == 0 {
                    break;
                }
            }
            let text: String = digits.iter().rev().collect();
            Ok(string(if value < 0 { format!("-{text}") } else { text }))
        },
        ("intValue", _) => |rt, _, args| Ok(Value::I(big_int(rt, &args[0])? as i32)),
        ("longValue", _) => |rt, _, args| Ok(Value::J(big_int(rt, &args[0])? as i64)),
        ("doubleValue", _) => |rt, _, args| Ok(Value::D(big_int(rt, &args[0])? as f64)),
        ("floatValue", _) => |rt, _, args| Ok(Value::F(big_int(rt, &args[0])? as f32)),
        ("intValueExact", _) => |rt, _, args| i32::try_from(big_int(rt, &args[0])?).map(Value::I).map_err(|_| rt.throwable("java/lang/ArithmeticException", Some("BigInteger out of int range".to_owned()))),
        ("longValueExact", _) => |rt, _, args| i64::try_from(big_int(rt, &args[0])?).map(Value::J).map_err(|_| rt.throwable("java/lang/ArithmeticException", Some("BigInteger out of long range".to_owned()))),
        ("bitLength", _) => |rt, _, args| {
            let value = big_int(rt, &args[0])?;
            let magnitude = if value < 0 { !value } else { value };
            Ok(Value::I(128 - magnitude.leading_zeros() as i32))
        },
        ("testBit", _) => |rt, _, args| Ok(boolean(big_int(rt, &args[0])? >> args[1].i().clamp(0, 127) & 1 == 1)),
        ("shiftLeft", _) => |rt, _, args| big_int(rt, &args[0])?.checked_shl(args[1].i().max(0) as u32).map(int_value).ok_or_else(|| too_big(rt)),
        ("shiftRight", _) => |rt, _, args| Ok(int_value(big_int(rt, &args[0])? >> args[1].i().clamp(0, 127))),
        _ => return None,
    };
    Some(native)
}

fn decimal_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "(Ljava/lang/String;)V") => |rt, _, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            let (unscaled, scale) = parse_decimal(&text).ok_or_else(|| rt.throwable("java/lang/NumberFormatException", Some(format!("Character array is missing \"exponent\" mark 'e' or 'E'. ({text})"))))?;
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::Decimal(unscaled, scale));
            Ok(Value::Void)
        },
        ("<init>", "(I)V" | "(J)V") => |rt, _, args| {
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::Decimal(i128::from(args[1].j()), 0));
            Ok(Value::Void)
        },
        ("<init>", "(Ljava/math/BigInteger;)V") => |rt, _, args| {
            let value = big_int(rt, &args[1])?;
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::Decimal(value, 0));
            Ok(Value::Void)
        },
        ("valueOf", "(J)Ljava/math/BigDecimal;") => |_, _, args| Ok(decimal_value(i128::from(args[0].j()), 0)),
        ("valueOf", "(JI)Ljava/math/BigDecimal;") => |_, _, args| Ok(decimal_value(i128::from(args[0].j()), args[1].i())),
        ("valueOf", "(D)Ljava/math/BigDecimal;") => |rt, _, args| {
            let text = calcite_java::double_to_string(args[0].d());
            parse_decimal(&text).map(|(unscaled, scale)| decimal_value(unscaled, scale)).ok_or_else(|| rt.throwable("java/lang/NumberFormatException", Some(text)))
        },
        ("scale", _) => |rt, _, args| Ok(Value::I(decimal(rt, &args[0])?.1)),
        ("precision", _) => |rt, _, args| Ok(Value::I(digit_count(decimal(rt, &args[0])?.0))),
        ("unscaledValue", _) => |rt, _, args| Ok(int_value(decimal(rt, &args[0])?.0)),
        ("signum", _) => |rt, _, args| Ok(Value::I(decimal(rt, &args[0])?.0.signum() as i32)),
        ("negate", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(decimal_value(-unscaled, scale))
        },
        ("abs", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(decimal_value(unscaled.abs(), scale))
        },
        ("add", _) => |rt, _, args| {
            let (a, b, scale) = aligned(rt, decimal(rt, &args[0])?, decimal(rt, &args[1])?)?;
            a.checked_add(b).map(|sum| decimal_value(sum, scale)).ok_or_else(|| too_big(rt))
        },
        ("subtract", _) => |rt, _, args| {
            let (a, b, scale) = aligned(rt, decimal(rt, &args[0])?, decimal(rt, &args[1])?)?;
            a.checked_sub(b).map(|difference| decimal_value(difference, scale)).ok_or_else(|| too_big(rt))
        },
        ("multiply", _) => |rt, _, args| {
            let (left, right) = (decimal(rt, &args[0])?, decimal(rt, &args[1])?);
            left.0.checked_mul(right.0).map(|product| decimal_value(product, left.1 + right.1)).ok_or_else(|| too_big(rt))
        },
        ("compareTo", _) => |rt, _, args| {
            let (a, b, _) = aligned(rt, decimal(rt, &args[0])?, decimal(rt, &args[1])?)?;
            Ok(Value::I(a.cmp(&b) as i32))
        },
        ("equals", _) => |rt, _, args| {
            let other = args[1].r().and_then(|obj| match &*obj.borrow() {
                Kind::Decimal(unscaled, scale) => Some((*unscaled, *scale)),
                _ => None,
            });
            Ok(boolean(other == Some(decimal(rt, &args[0])?)))
        },
        ("hashCode", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(Value::I(decimal_hash(unscaled, scale)))
        },
        ("toString", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(string(decimal_text(unscaled, scale)))
        },
        ("toPlainString", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(string(plain_text(unscaled, scale)))
        },
        ("stripTrailingZeros", _) => |rt, _, args| {
            let (mut unscaled, mut scale) = decimal(rt, &args[0])?;
            if unscaled == 0 {
                return Ok(decimal_value(0, 0));
            }
            while unscaled % 10 == 0 {
                unscaled /= 10;
                scale -= 1;
            }
            Ok(decimal_value(unscaled, scale))
        },
        ("setScale", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            let wanted = args[1].i();
            let mode = match args.get(2) {
                Some(mode) => rounding_mode(rt, mode),
                None => "UNNECESSARY".to_owned(),
            };
            Ok(decimal_value(rescale(rt, unscaled, scale, wanted, &mode)?, wanted))
        },
        ("toBigInteger", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            truncate(unscaled, scale).map(int_value).ok_or_else(|| too_big(rt))
        },
        ("toBigIntegerExact", _) => |rt, _, args| Ok(int_value(exact(rt, args, i128::MIN, i128::MAX)?)),
        ("intValue", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(Value::I(truncate(unscaled, scale).unwrap_or_default() as i32))
        },
        ("longValue", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(Value::J(truncate(unscaled, scale).unwrap_or_default() as i64))
        },
        ("doubleValue", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(Value::D(to_f64(unscaled, scale)))
        },
        ("floatValue", _) => |rt, _, args| {
            let (unscaled, scale) = decimal(rt, &args[0])?;
            Ok(Value::F(to_f64(unscaled, scale) as f32))
        },
        ("byteValueExact", _) => |rt, _, args| Ok(Value::I(exact(rt, args, i128::from(i8::MIN), i128::from(i8::MAX))? as i32)),
        ("shortValueExact", _) => |rt, _, args| Ok(Value::I(exact(rt, args, i128::from(i16::MIN), i128::from(i16::MAX))? as i32)),
        ("intValueExact", _) => |rt, _, args| Ok(Value::I(exact(rt, args, i128::from(i32::MIN), i128::from(i32::MAX))? as i32)),
        ("longValueExact", _) => |rt, _, args| Ok(Value::J(exact(rt, args, i128::from(i64::MIN), i128::from(i64::MAX))? as i64)),
        _ => return None,
    };
    Some(native)
}
