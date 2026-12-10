//! `java.text.DecimalFormat` and `NumberFormat`: patterns such as `#,##0.00`, `0.#`, `0%`, rounding half-even on the
//! digits Java prints for the number, as `DecimalFormat` does.

use crate::class::JResult;
use crate::jdk::{Native, arg_str, string};
use crate::rt::Rt;
use crate::value::{Kind, Obj, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Format {
    pub prefix: String,
    pub suffix: String,
    pub min_integer: usize,
    pub min_fraction: usize,
    pub max_fraction: usize,
    /// Digits per group, 0 for none.
    pub grouping: usize,
    pub percent: bool,
    pub mode: String,
}

impl Default for Format {
    fn default() -> Format {
        // NumberFormat.getInstance(): grouping by thousands, up to three fraction digits.
        Format { prefix: String::new(), suffix: String::new(), min_integer: 1, min_fraction: 0, max_fraction: 3, grouping: 3, percent: false, mode: "HALF_EVEN".to_owned() }
    }
}

/// Reads a pattern's positive part.
pub fn parse_pattern(pattern: &str) -> Format {
    let positive = pattern.split(';').next().unwrap_or_default();
    let is_digit = |c: char| matches!(c, '#' | '0' | ',' | '.');
    let start = positive.find(is_digit).unwrap_or(positive.len());
    let end = positive.rfind(is_digit).map_or(start, |at| at + 1);
    let unquote = |text: &str| text.replace('\'', "");
    let (prefix, number, suffix) = (unquote(&positive[..start]), &positive[start..end], unquote(&positive[end..]));
    let (integer, fraction) = number.split_once('.').unwrap_or((number, ""));
    let grouping = integer.rfind(',').map_or(0, |at| integer.len() - at - 1);
    Format {
        percent: prefix.contains('%') || suffix.contains('%'),
        prefix,
        suffix,
        // A pattern with a decimal point and no 0 ("#.##", ".##") shows one integer digit, as Java reads it.
        min_integer: match integer.chars().filter(|c| *c == '0').count() {
            0 if number.contains('.') => 1,
            zeros => zeros,
        },
        min_fraction: fraction.chars().filter(|c| *c == '0').count(),
        max_fraction: fraction.chars().filter(|c| matches!(c, '0' | '#')).count(),
        grouping,
        mode: "HALF_EVEN".to_owned(),
    }
}

/// The exact decimal value of a double, as `DecimalFormat` rounds it (not the shortest text that reads back).
pub fn exact(number: f64) -> String {
    let text = format!("{number:.1100}");
    let text = text.trim_end_matches('0');
    text.strip_suffix('.').unwrap_or(text).to_owned()
}

/// Adds one to a string of decimal digits, returning whether it carried out of the top.
fn increment(digits: &mut [u8]) -> bool {
    for digit in digits.iter_mut().rev() {
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            return false;
        }
    }
    true
}

/// Formats a number written in plain or exponent decimal (`1.5`, `1.0E10`, `-42`), exactly.
pub fn format(format: &Format, text: &str) -> String {
    if text == "NaN" {
        return "NaN".to_owned();
    }
    if text.ends_with("Infinity") {
        return format!("{}{}∞{}", if text.starts_with('-') { "-" } else { "" }, format.prefix, format.suffix);
    }
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i64>().unwrap_or(0)),
        None => (unsigned, 0),
    };
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !integer.chars().chain(fraction.chars()).all(|c| c.is_ascii_digit()) {
        return text.to_owned();
    }
    // All digits, and where the decimal point falls in them.
    let mut digits: Vec<u8> = integer.bytes().chain(fraction.bytes()).collect();
    let mut point = integer.len() as i64 + exponent + if format.percent { 2 } else { 0 };
    if point < 0 {
        let mut padded = vec![b'0'; (-point) as usize];
        padded.extend(digits);
        digits = padded;
        point = 0;
    }
    while (digits.len() as i64) < point {
        digits.push(b'0');
    }
    let mut point = point as usize;
    let keep = point + format.max_fraction;
    if digits.len() > keep {
        let rest = digits.split_off(keep);
        let first = rest[0];
        let beyond = rest[1..].iter().any(|digit| *digit != b'0');
        let nonzero = first != b'0' || beyond;
        let last_odd = digits.last().is_some_and(|digit| (digit - b'0') % 2 == 1);
        let up = match format.mode.as_str() {
            "HALF_UP" => first >= b'5',
            "HALF_DOWN" => first > b'5' || (first == b'5' && beyond),
            "UP" => nonzero,
            "DOWN" => false,
            "CEILING" => nonzero && !negative,
            "FLOOR" => nonzero && negative,
            _ => first > b'5' || (first == b'5' && (beyond || last_odd)),
        };
        if up && increment(&mut digits) {
            digits.insert(0, b'1');
            point += 1;
        }
    }
    let (integer, fraction) = digits.split_at(point.min(digits.len()));
    let mut integer = String::from_utf8_lossy(integer).trim_start_matches('0').to_owned();
    let mut fraction = String::from_utf8_lossy(fraction).into_owned();
    while integer.len() < format.min_integer {
        integer.insert(0, '0');
    }
    while fraction.len() > format.min_fraction && fraction.ends_with('0') {
        fraction.pop();
    }
    while fraction.len() < format.min_fraction {
        fraction.push('0');
    }
    // With no digit to show on either side ("#.##" for 0), Java writes a single 0.
    if integer.is_empty() && fraction.is_empty() {
        integer.push('0');
    }
    if format.grouping > 0 && integer.len() > format.grouping {
        let mut grouped = String::new();
        for (index, digit) in integer.chars().enumerate() {
            if index > 0 && (integer.len() - index).is_multiple_of(format.grouping) {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        integer = grouped;
    }
    let number = if fraction.is_empty() { integer } else { format!("{integer}.{fraction}") };
    // Java keeps the sign of a negative number that rounds to zero ("-0.00").
    format!("{}{}{number}{}", if negative { "-" } else { "" }, format.prefix, format.suffix)
}

fn read(rt: &Rt<'_>, args: &[Value]) -> JResult<Format> {
    let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    let format = match &*obj.borrow() {
        Kind::NumberFormat(format) => format.clone(),
        _ => return Err(rt.throwable("java/lang/ClassCastException", Some("not a NumberFormat".to_owned()))),
    };
    Ok(format)
}

fn change(rt: &Rt<'_>, args: &[Value], apply: impl FnOnce(&mut Format)) -> JResult<Value> {
    let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    if let Kind::NumberFormat(format) = &mut *obj.borrow_mut() {
        apply(format);
    }
    Ok(Value::Void)
}

fn value(format: Format) -> Value {
    Value::of(Obj::new(Kind::NumberFormat(format)))
}

pub fn method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "()V") => |rt, _, args| {
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::NumberFormat(parse_pattern("#,##0.###")));
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, _, args| {
            let pattern = arg_str(args, 1).unwrap_or_default();
            args[0].r().ok_or_else(|| rt.null_pointer())?.replace(Kind::NumberFormat(parse_pattern(&pattern)));
            Ok(Value::Void)
        },
        ("getInstance" | "getNumberInstance", _) => |_, _, _| Ok(value(Format::default())),
        ("getIntegerInstance", _) => |_, _, _| Ok(value(Format { max_fraction: 0, ..Format::default() })),
        ("getPercentInstance", _) => |_, _, _| Ok(value(Format { max_fraction: 0, percent: true, suffix: "%".to_owned(), ..Format::default() })),
        ("applyPattern", _) => |rt, _, args| {
            let pattern = arg_str(args, 1).unwrap_or_default();
            change(rt, args, |format| *format = Format { mode: format.mode.clone(), ..parse_pattern(&pattern) })
        },
        ("setMaximumFractionDigits", _) => |rt, _, args| {
            let digits = args[1].i().max(0) as usize;
            change(rt, args, |format| {
                format.max_fraction = digits;
                format.min_fraction = format.min_fraction.min(digits);
            })
        },
        ("setMinimumFractionDigits", _) => |rt, _, args| {
            let digits = args[1].i().max(0) as usize;
            change(rt, args, |format| {
                format.min_fraction = digits;
                format.max_fraction = format.max_fraction.max(digits);
            })
        },
        ("setMinimumIntegerDigits", _) => |rt, _, args| {
            let digits = args[1].i().max(0) as usize;
            change(rt, args, |format| format.min_integer = digits)
        },
        ("setMaximumIntegerDigits", _) => |_, _, _| Ok(Value::Void),
        ("setGroupingUsed", _) => |rt, _, args| {
            let used = args[1].z();
            change(rt, args, |format| format.grouping = if used { format.grouping.max(3) } else { 0 })
        },
        ("setGroupingSize", _) => |rt, _, args| {
            let size = args[1].i().max(0) as usize;
            change(rt, args, |format| format.grouping = size)
        },
        ("setRoundingMode", _) => |rt, _, args| {
            let mode = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Opaque(name) => name.rsplit('.').next().unwrap_or("HALF_EVEN").to_owned(),
                    _ => "HALF_EVEN".to_owned(),
                },
                None => "HALF_EVEN".to_owned(),
            };
            change(rt, args, |format| format.mode = mode)
        },
        ("setPositivePrefix", _) => |rt, _, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            change(rt, args, |format| format.prefix = text)
        },
        ("setPositiveSuffix", _) => |rt, _, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            change(rt, args, |format| format.suffix = text)
        },
        ("setDecimalFormatSymbols" | "setParseIntegerOnly" | "setDecimalSeparatorAlwaysShown", _) => |_, _, _| Ok(Value::Void),
        ("format", "(D)Ljava/lang/String;" | "(Ljava/lang/Object;)Ljava/lang/String;") => |rt, _, args| {
            let format = read(rt, args)?;
            let text = match &args[1] {
                Value::D(number) => exact(*number),
                other => match other.r() {
                    Some(obj) => {
                        let real = match &*obj.borrow() {
                            Kind::Boxed(crate::value::Boxed::Double(real)) => Some(*real),
                            Kind::Boxed(crate::value::Boxed::Float(real)) => Some(f64::from(*real)),
                            _ => None,
                        };
                        match real {
                            Some(real) => exact(real),
                            None => crate::jdk::text_of(rt, &obj),
                        }
                    }
                    None => return Err(rt.throwable("java/lang/IllegalArgumentException", Some("Cannot format given Object as a Number".to_owned()))),
                },
            };
            Ok(string(self::format(&format, &text)))
        },
        ("format", "(J)Ljava/lang/String;") => |rt, _, args| {
            let format = read(rt, args)?;
            Ok(string(self::format(&format, &args[1].j().to_string())))
        },
        ("parse", _) => |rt, _, args| {
            let text = arg_str(args, 1).unwrap_or_default().replace(',', "");
            let format = read(rt, args)?;
            let trimmed = text.trim_start_matches(format.prefix.as_str()).trim_end_matches(format.suffix.as_str()).to_owned();
            match trimmed.parse::<i64>() {
                Ok(whole) => Ok(Value::of(Obj::new(Kind::Boxed(crate::value::Boxed::Long(whole))))),
                Err(_) => trimmed
                    .parse::<f64>()
                    .map(|real| Value::of(Obj::new(Kind::Boxed(crate::value::Boxed::Double(real)))))
                    .map_err(|_| rt.throwable("java/text/ParseException", Some(format!("Unparseable number: \"{text}\"")))),
            }
        },
        ("toPattern", _) => |rt, _, args| {
            let format = read(rt, args)?;
            let integer = if format.grouping > 0 { format!("#,{}{}", "#".repeat(format.grouping.saturating_sub(format.min_integer.max(1))), "0".repeat(format.min_integer.max(1))) } else { "0".repeat(format.min_integer.max(1)) };
            let fraction = format!("{}{}", "0".repeat(format.min_fraction), "#".repeat(format.max_fraction - format.min_fraction));
            Ok(string(format!("{}{integer}{}{fraction}{}", format.prefix, if fraction.is_empty() { "" } else { "." }, format.suffix)))
        },
        _ => return None,
    };
    Some(native)
}
