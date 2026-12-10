//! `java.time`: `Duration` and `Instant` kept as nanosecond counts, and `LocalDateTime`, `LocalDate` and `LocalTime`
//! with `DateTimeFormatter` patterns. Local time is UTC: the converted runtime does not read the host's time zone.

use crate::class::JResult;
use crate::jdk::{Native, boolean, string};
use crate::rt::Rt;
use crate::value::{Kind, Obj, Value};

const SECOND: i128 = 1_000_000_000;

fn duration(nanos: i128) -> Value {
    Value::of(Obj::new(Kind::Duration(nanos)))
}

fn instant(nanos: i128) -> Value {
    Value::of(Obj::new(Kind::Instant(nanos)))
}

fn nanos_of(rt: &Rt<'_>, value: &Value) -> JResult<i128> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Duration(nanos) | Kind::Instant(nanos) => Ok(*nanos),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a Duration or Instant".to_owned()))),
    }
}

fn long(rt: &Rt<'_>, value: i128) -> JResult<Value> {
    i64::try_from(value).map(Value::J).map_err(|_| rt.throwable("java/lang/ArithmeticException", Some("long overflow".to_owned())))
}

/// `Duration.toString()`: ISO-8601, as `PT1H2M3.5S`.
pub fn duration_text(nanos: i128) -> String {
    if nanos == 0 {
        return "PT0S".to_owned();
    }
    let seconds = nanos.div_euclid(SECOND);
    let fraction = nanos.rem_euclid(SECOND);
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let mut secs = seconds % 60;
    let mut out = String::from("PT");
    if hours != 0 {
        out.push_str(&format!("{hours}H"));
    }
    if minutes != 0 {
        out.push_str(&format!("{minutes}M"));
    }
    if secs == 0 && fraction == 0 && out.len() > 2 {
        return out;
    }
    let mut fraction_text = String::new();
    if fraction > 0 {
        // Java prints a negative fractional second by borrowing one second.
        let (whole, part) = if secs < 0 { (secs + 1, SECOND - fraction) } else { (secs, fraction) };
        secs = whole;
        fraction_text = format!(".{part:09}").trim_end_matches('0').to_owned();
        if seconds < 0 && whole == 0 {
            out.push('-');
        }
    }
    out.push_str(&format!("{secs}{fraction_text}S"));
    out
}

/// The calendar fields of a moment: year, month, day, hour, minute, second, nanosecond, day of week (1 = Monday).
pub struct Fields {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub nano: i128,
    pub weekday: i64,
}

pub fn fields(nanos: i128) -> Fields {
    let seconds = nanos.div_euclid(SECOND) as i64;
    let days = seconds.div_euclid(86_400);
    let in_day = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    Fields { year, month, day, hour: in_day / 3600, minute: (in_day % 3600) / 60, second: in_day % 60, nano: nanos.rem_euclid(SECOND), weekday: (days + 3).rem_euclid(7) + 1 }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// Formats with a `DateTimeFormatter` pattern (the common letters: y M d H h m s S a E, and quoted text).
pub fn format_pattern(pattern: &str, nanos: i128) -> String {
    let at = fields(nanos);
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        let letter = chars[index];
        if letter == '\'' {
            let end = chars[index + 1..].iter().position(|c| *c == '\'').map_or(chars.len(), |end| index + 1 + end);
            if end == index + 1 {
                out.push('\'');
            } else {
                out.extend(&chars[index + 1..end]);
            }
            index = end + 1;
            continue;
        }
        if !letter.is_ascii_alphabetic() {
            out.push(letter);
            index += 1;
            continue;
        }
        let mut count = 1;
        while index + count < chars.len() && chars[index + count] == letter {
            count += 1;
        }
        let number = |value: i64| format!("{value:0count$}");
        match letter {
            'y' | 'u' => out.push_str(&if count == 2 { format!("{:02}", at.year.rem_euclid(100)) } else { number(at.year) }),
            'M' | 'L' => out.push_str(&match count {
                1 | 2 => number(at.month),
                3 => MONTHS[(at.month - 1) as usize][..3].to_owned(),
                _ => MONTHS[(at.month - 1) as usize].to_owned(),
            }),
            'd' => out.push_str(&number(at.day)),
            'H' => out.push_str(&number(at.hour)),
            'h' => out.push_str(&number(if at.hour % 12 == 0 { 12 } else { at.hour % 12 })),
            'm' => out.push_str(&number(at.minute)),
            's' => out.push_str(&number(at.second)),
            'S' => out.push_str(&format!("{:09}", at.nano)[..count.min(9)]),
            'a' => out.push_str(if at.hour < 12 { "AM" } else { "PM" }),
            'E' => out.push_str(if count >= 4 { DAYS[(at.weekday - 1) as usize] } else { &DAYS[(at.weekday - 1) as usize][..3] }),
            'e' => out.push_str(&number(at.weekday)),
            other => out.extend(std::iter::repeat_n(other, count)),
        }
        index += count;
    }
    out
}

/// `Instant.toString()`: ISO-8601 in UTC, as `2026-12-09T20:23:00Z`.
pub fn instant_text(nanos: i128) -> String {
    // Unlike LocalDateTime, Instant always prints its seconds.
    let at = fields(nanos);
    let mut text = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", at.year, at.month, at.day, at.hour, at.minute, at.second);
    if at.nano > 0 {
        let fraction = at.nano;
        text.push('.');
        text.push_str(&if fraction % 1_000_000 == 0 { format!("{:03}", fraction / 1_000_000) } else if fraction % 1000 == 0 { format!("{:06}", fraction / 1000) } else { format!("{fraction:09}") });
    }
    text.push('Z');
    text
}

/// `LocalDateTime.toString()`: `2026-12-09T20:23` with seconds and fractions only when present.
pub fn local_text(nanos: i128) -> String {
    let at = fields(nanos);
    let mut text = format!("{:04}-{:02}-{:02}T{:02}:{:02}", at.year, at.month, at.day, at.hour, at.minute);
    if at.second != 0 || at.nano != 0 {
        text.push_str(&format!(":{:02}", at.second));
    }
    if at.nano > 0 {
        let fraction = at.nano;
        text.push('.');
        text.push_str(&if fraction % 1_000_000 == 0 { format!("{:03}", fraction / 1_000_000) } else if fraction % 1000 == 0 { format!("{:06}", fraction / 1000) } else { format!("{fraction:09}") });
    }
    text
}


fn local(nanos: i128, kind: LocalKind) -> Value {
    Value::of(Obj::new(Kind::Local8601(nanos, kind as u8)))
}

#[derive(Clone, Copy)]
pub enum LocalKind {
    DateTime = 0,
    Date = 1,
    Time = 2,
}

fn local_of(rt: &Rt<'_>, value: &Value) -> JResult<(i128, u8)> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Local8601(nanos, kind) => Ok((*nanos, *kind)),
        Kind::Instant(nanos) => Ok((*nanos, 0)),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a date or time".to_owned()))),
    }
}

/// `toString` of `LocalDate` (0), `LocalTime` (2) or `LocalDateTime` (0).
pub fn local_kind_text(nanos: i128, kind: u8) -> String {
    let full = local_text(nanos);
    match kind {
        1 => full[..10].to_owned(),
        2 => full[11..].to_owned(),
        _ => full,
    }
}

fn formatter(pattern: &str) -> Value {
    Value::of(Obj::new(Kind::Formatter(pattern.to_owned())))
}

pub fn get_static(class: &str, field: &str) -> Option<Value> {
    Some(match (class, field) {
        ("java/time/format/DateTimeFormatter", "ISO_LOCAL_DATE" | "ISO_DATE" | "BASIC_ISO_DATE") => formatter(if field == "BASIC_ISO_DATE" { "yyyyMMdd" } else { "yyyy-MM-dd" }),
        ("java/time/format/DateTimeFormatter", "ISO_LOCAL_TIME" | "ISO_TIME") => formatter("HH:mm:ss"),
        ("java/time/format/DateTimeFormatter", "ISO_LOCAL_DATE_TIME" | "ISO_DATE_TIME") => formatter("yyyy-MM-dd'T'HH:mm:ss"),
        ("java/time/format/DateTimeFormatter", "ISO_INSTANT") => formatter("yyyy-MM-dd'T'HH:mm:ss'Z'"),
        ("java/time/ZoneOffset", "UTC") | ("java/time/ZoneId", "UTC") => Value::of(Obj::new(Kind::Opaque("java/time/ZoneOffset".to_owned()))),
        ("java/time/Duration", "ZERO") => duration(0),
        ("java/time/Instant", "EPOCH") => instant(0),
        _ => return None,
    })
}

fn now() -> i128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos() as i128)
}

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        ("java/time/Duration", "ofDays") => |_, _, args| Ok(duration(i128::from(args[0].j()) * 86_400 * SECOND)),
        ("java/time/Duration", "ofHours") => |_, _, args| Ok(duration(i128::from(args[0].j()) * 3600 * SECOND)),
        ("java/time/Duration", "ofMinutes") => |_, _, args| Ok(duration(i128::from(args[0].j()) * 60 * SECOND)),
        ("java/time/Duration", "ofSeconds") => |_, _, args| Ok(duration(i128::from(args[0].j()) * SECOND + args.get(1).map_or(0, |nanos| i128::from(nanos.j())))),
        ("java/time/Duration", "ofMillis") => |_, _, args| Ok(duration(i128::from(args[0].j()) * 1_000_000)),
        ("java/time/Duration", "ofNanos") => |_, _, args| Ok(duration(i128::from(args[0].j()))),
        ("java/time/Duration", "parse") => |rt, _, args| {
            let text = crate::jdk::arg_str(args, 0).ok_or_else(|| rt.null_pointer())?;
            parse_duration(&text).map(duration).ok_or_else(|| rt.throwable("java/time/format/DateTimeParseException", Some(format!("Text cannot be parsed to a Duration: {text}"))))
        },
        ("java/time/Duration", "between") => |rt, _, args| {
            let start = nanos_of(rt, &args[0])?;
            let end = nanos_of(rt, &args[1])?;
            Ok(duration(end - start))
        },
        ("java/time/Duration", "toDays") => |rt, _, args| long(rt, nanos_of(rt, &args[0])? / (86_400 * SECOND)),
        ("java/time/Duration", "toHours") => |rt, _, args| long(rt, nanos_of(rt, &args[0])? / (3600 * SECOND)),
        ("java/time/Duration", "toMinutes") => |rt, _, args| long(rt, nanos_of(rt, &args[0])? / (60 * SECOND)),
        ("java/time/Duration", "toSeconds" | "getSeconds") => |rt, _, args| long(rt, nanos_of(rt, &args[0])?.div_euclid(SECOND)),
        ("java/time/Duration", "toMillis") => |rt, _, args| long(rt, nanos_of(rt, &args[0])?.div_euclid(1_000_000)),
        ("java/time/Duration", "toNanos") => |rt, _, args| long(rt, nanos_of(rt, &args[0])?),
        ("java/time/Duration", "getNano") => |rt, _, args| Ok(Value::I(nanos_of(rt, &args[0])?.rem_euclid(SECOND) as i32)),
        ("java/time/Duration", "toHoursPart") => |rt, _, args| Ok(Value::I((nanos_of(rt, &args[0])? / (3600 * SECOND) % 24) as i32)),
        ("java/time/Duration", "toMinutesPart") => |rt, _, args| Ok(Value::I((nanos_of(rt, &args[0])? / (60 * SECOND) % 60) as i32)),
        ("java/time/Duration", "toSecondsPart") => |rt, _, args| Ok(Value::I((nanos_of(rt, &args[0])? / SECOND % 60) as i32)),
        ("java/time/Duration", "toMillisPart") => |rt, _, args| Ok(Value::I((nanos_of(rt, &args[0])? / 1_000_000 % 1000) as i32)),
        ("java/time/Duration", "toDaysPart") => |rt, _, args| long(rt, nanos_of(rt, &args[0])? / (86_400 * SECOND)),
        ("java/time/Duration", "plus") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? + nanos_of(rt, &args[1])?)),
        ("java/time/Duration", "minus") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? - nanos_of(rt, &args[1])?)),
        ("java/time/Duration", "plusSeconds") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? + i128::from(args[1].j()) * SECOND)),
        ("java/time/Duration", "plusMillis") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? + i128::from(args[1].j()) * 1_000_000)),
        ("java/time/Duration", "plusMinutes") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? + i128::from(args[1].j()) * 60 * SECOND)),
        ("java/time/Duration", "multipliedBy") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])? * i128::from(args[1].j()))),
        ("java/time/Duration", "dividedBy") => |rt, descriptor, args| {
            let nanos = nanos_of(rt, &args[0])?;
            if descriptor.starts_with("(Ljava/time/Duration;)") {
                let divisor = nanos_of(rt, &args[1])?;
                if divisor == 0 {
                    return Err(rt.throwable("java/lang/ArithmeticException", Some("Cannot divide by zero".to_owned())));
                }
                return long(rt, nanos / divisor);
            }
            let divisor = i128::from(args[1].j());
            if divisor == 0 {
                return Err(rt.throwable("java/lang/ArithmeticException", Some("Cannot divide by zero".to_owned())));
            }
            Ok(duration(nanos / divisor))
        },
        ("java/time/Duration", "negated") => |rt, _, args| Ok(duration(-nanos_of(rt, &args[0])?)),
        ("java/time/Duration", "abs") => |rt, _, args| Ok(duration(nanos_of(rt, &args[0])?.abs())),
        ("java/time/Duration", "isZero") => |rt, _, args| Ok(boolean(nanos_of(rt, &args[0])? == 0)),
        ("java/time/Duration", "isNegative") => |rt, _, args| Ok(boolean(nanos_of(rt, &args[0])? < 0)),
        ("java/time/Duration", "isPositive") => |rt, _, args| Ok(boolean(nanos_of(rt, &args[0])? > 0)),
        ("java/time/Instant", "now") => |_, _, _| Ok(instant(now())),
        ("java/time/Instant", "ofEpochMilli") => |_, _, args| Ok(instant(i128::from(args[0].j()) * 1_000_000)),
        ("java/time/Instant", "ofEpochSecond") => |_, _, args| Ok(instant(i128::from(args[0].j()) * SECOND + args.get(1).map_or(0, |nanos| i128::from(nanos.j())))),
        ("java/time/Instant", "toEpochMilli") => |rt, _, args| long(rt, nanos_of(rt, &args[0])?.div_euclid(1_000_000)),
        ("java/time/Instant", "getEpochSecond") => |rt, _, args| long(rt, nanos_of(rt, &args[0])?.div_euclid(SECOND)),
        ("java/time/Instant", "getNano") => |rt, _, args| Ok(Value::I(nanos_of(rt, &args[0])?.rem_euclid(SECOND) as i32)),
        ("java/time/Instant", "plus") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? + nanos_of(rt, &args[1])?)),
        ("java/time/Instant", "minus") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? - nanos_of(rt, &args[1])?)),
        ("java/time/Instant", "plusMillis") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? + i128::from(args[1].j()) * 1_000_000)),
        ("java/time/Instant", "plusSeconds") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? + i128::from(args[1].j()) * SECOND)),
        ("java/time/Instant", "minusMillis") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? - i128::from(args[1].j()) * 1_000_000)),
        ("java/time/Instant", "minusSeconds") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])? - i128::from(args[1].j()) * SECOND)),
        ("java/time/Instant", "isBefore") => |rt, _, args| Ok(boolean(nanos_of(rt, &args[0])? < nanos_of(rt, &args[1])?)),
        ("java/time/Instant", "isAfter") => |rt, _, args| Ok(boolean(nanos_of(rt, &args[0])? > nanos_of(rt, &args[1])?)),
        ("java/time/Duration" | "java/time/Instant", "compareTo") => |rt, _, args| Ok(Value::I(nanos_of(rt, &args[0])?.cmp(&nanos_of(rt, &args[1])?) as i32)),
        ("java/time/Duration" | "java/time/Instant", "equals") => |rt, _, args| {
            let this = nanos_of(rt, &args[0])?;
            let same_kind = match (args[0].r(), args[1].r()) {
                (Some(left), Some(right)) => std::mem::discriminant(&*left.borrow()) == std::mem::discriminant(&*right.borrow()),
                _ => false,
            };
            Ok(boolean(same_kind && nanos_of(rt, &args[1]).is_ok_and(|other| other == this)))
        },
        ("java/time/Duration" | "java/time/Instant", "hashCode") => |rt, _, args| {
            let nanos = nanos_of(rt, &args[0])?;
            let seconds = nanos.div_euclid(SECOND) as i64;
            Ok(Value::I((seconds ^ (seconds >> 32)) as i32 + 51 * nanos.rem_euclid(SECOND) as i32))
        },
        ("java/time/format/DateTimeFormatter", "ofPattern") => |rt, _, args| Ok(formatter(&crate::jdk::arg_str(args, 0).ok_or_else(|| rt.null_pointer())?)),
        ("java/time/format/DateTimeFormatter", "withZone" | "withLocale") => |_, _, args| Ok(args[0].clone()),
        ("java/time/format/DateTimeFormatter", "format") => |rt, _, args| {
            let pattern = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Formatter(pattern) => pattern.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            let (nanos, _) = local_of(rt, &args[1])?;
            Ok(string(format_pattern(&pattern, nanos)))
        },
        ("java/time/LocalDateTime" | "java/time/ZonedDateTime" | "java/time/OffsetDateTime", "now") => |_, _, _| Ok(local(now(), LocalKind::DateTime)),
        // ISO-8601 with an offset ("2026-09-15T11:20:48+00:00", "...Z"), held as the UTC instant it names.
        ("java/time/ZonedDateTime" | "java/time/OffsetDateTime" | "java/time/Instant", "parse") if descriptor == "(Ljava/lang/CharSequence;)Ljava/time/ZonedDateTime;" || descriptor == "(Ljava/lang/CharSequence;)Ljava/time/OffsetDateTime;" || descriptor == "(Ljava/lang/CharSequence;)Ljava/time/Instant;" => |rt, descriptor, args| {
            let text = crate::jdk::arg_str(args, 0).ok_or_else(|| rt.null_pointer())?;
            let nanos = parse_offset_date_time(&text).ok_or_else(|| rt.throwable("java/time/format/DateTimeParseException", Some(format!("Text '{text}' could not be parsed at index 0"))))?;
            Ok(if descriptor.ends_with("Instant;") { instant(nanos) } else { local(nanos, LocalKind::DateTime) })
        },
        ("java/time/ZonedDateTime" | "java/time/OffsetDateTime", "toInstant") => |rt, _, args| Ok(instant(local_of(rt, &args[0])?.0)),
        ("java/time/ZonedDateTime" | "java/time/OffsetDateTime", "toEpochSecond") => |rt, _, args| Ok(Value::J(local_of(rt, &args[0])?.0.div_euclid(SECOND) as i64)),
        // A Date is held as the instant it names.
        ("java/util/Date", "from") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])?)),
        ("java/util/Date", "<init>") => |_, descriptor, args| {
            let nanos = if descriptor == "(J)V" { i128::from(args[1].j()) * 1_000_000 } else { now() };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Instant(nanos));
            }
            Ok(Value::Void)
        },
        ("java/util/Date", "getTime") => |rt, _, args| Ok(Value::J(nanos_of(rt, &args[0])?.div_euclid(1_000_000) as i64)),
        ("java/util/Date", "toInstant") => |rt, _, args| Ok(instant(nanos_of(rt, &args[0])?)),
        ("java/time/LocalDateTime", "ofEpochSecond") => |_, _, args| Ok(local(i128::from(args[0].j()) * SECOND + i128::from(args[1].i()), LocalKind::DateTime)),
        ("java/time/LocalDateTime", "ofInstant") | ("java/time/ZonedDateTime", "ofInstant") => |rt, _, args| Ok(local(local_of(rt, &args[0])?.0, LocalKind::DateTime)),
        ("java/time/ZoneId", "systemDefault") | ("java/time/ZoneOffset", "ofHours" | "ofTotalSeconds") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/time/ZoneOffset".to_owned())))),
        ("java/time/LocalDate", "now") => |_, _, _| Ok(local(now(), LocalKind::Date)),
        ("java/time/LocalTime", "now") => |_, _, _| Ok(local(now(), LocalKind::Time)),
        ("java/time/LocalDateTime" | "java/time/LocalDate" | "java/time/LocalTime" | "java/time/ZonedDateTime" | "java/time/OffsetDateTime", "format") => |rt, _, args| {
            let (nanos, _) = local_of(rt, &args[0])?;
            let pattern = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Formatter(pattern) => pattern.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            Ok(string(format_pattern(&pattern, nanos)))
        },
        (_, "getYear") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).year as i32)),
        (_, "getMonthValue") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).month as i32)),
        (_, "getDayOfMonth") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).day as i32)),
        (_, "getHour") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).hour as i32)),
        (_, "getMinute") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).minute as i32)),
        (_, "getSecond") => |rt, _, args| Ok(Value::I(fields(local_of(rt, &args[0])?.0).second as i32)),
        ("java/time/LocalDateTime" | "java/time/LocalDate" | "java/time/LocalTime", "toString") => |rt, _, args| {
            let (nanos, kind) = local_of(rt, &args[0])?;
            Ok(string(local_kind_text(nanos, kind)))
        },
        ("java/time/LocalDateTime" | "java/time/LocalDate" | "java/time/LocalTime", "isBefore") => |rt, _, args| Ok(boolean(local_of(rt, &args[0])?.0 < local_of(rt, &args[1])?.0)),
        ("java/time/LocalDateTime" | "java/time/LocalDate" | "java/time/LocalTime", "isAfter") => |rt, _, args| Ok(boolean(local_of(rt, &args[0])?.0 > local_of(rt, &args[1])?.0)),
        ("java/time/Duration", "toString") => |rt, _, args| Ok(string(duration_text(nanos_of(rt, &args[0])?))),
        ("java/time/Instant", "toString") => |rt, _, args| Ok(string(instant_text(nanos_of(rt, &args[0])?))),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

/// `Duration.parse`: `[-]PnDTnHnMn.nS`, each part optional and signed.
fn parse_duration(text: &str) -> Option<i128> {
    let upper = text.to_ascii_uppercase();
    let (negative, rest) = match upper.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, upper.strip_prefix('+').unwrap_or(&upper)),
    };
    let rest = rest.strip_prefix('P')?;
    let (days, time) = match rest.split_once('T') {
        Some((days, time)) => (days, Some(time)),
        None => (rest, None),
    };
    let mut total: i128 = 0;
    let mut any = false;
    if !days.is_empty() {
        let count = days.strip_suffix('D')?;
        total += count.parse::<i128>().ok()? * 86_400 * SECOND;
        any = true;
    }
    if let Some(time) = time {
        if time.is_empty() {
            return None;
        }
        let mut number = String::new();
        for c in time.chars() {
            match c {
                'H' => {
                    total += number.parse::<i128>().ok()? * 3600 * SECOND;
                    number.clear();
                }
                'M' => {
                    total += number.parse::<i128>().ok()? * 60 * SECOND;
                    number.clear();
                }
                'S' => {
                    let (whole, fraction) = number.split_once(['.', ',']).unwrap_or((&number, ""));
                    let sign = if whole.starts_with('-') { -1 } else { 1 };
                    let whole_value: i128 = whole.parse().ok()?;
                    let digits = format!("{fraction:0<9}");
                    let fraction_value: i128 = if fraction.is_empty() { 0 } else { digits.get(..9)?.parse().ok()? };
                    total += whole_value * SECOND + sign * fraction_value;
                    number.clear();
                }
                c => number.push(c),
            }
            any = true;
        }
        if !number.is_empty() {
            return None;
        }
    }
    any.then_some(if negative { -total } else { total })
}

/// Nanoseconds since the epoch of an ISO-8601 date-time with an offset: `2026-09-15T11:20:48+00:00`,
/// `2026-09-15T11:20:48.5Z`, optionally followed by a bracketed zone id.
fn parse_offset_date_time(text: &str) -> Option<i128> {
    let text = text.split('[').next()?;
    let (date, rest) = text.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    let offset_at = rest.find(['Z', 'z', '+', '-'])?;
    let (time, offset) = rest.split_at(offset_at);
    let offset_seconds: i64 = if offset.eq_ignore_ascii_case("z") {
        0
    } else {
        let sign = if offset.starts_with('-') { -1 } else { 1 };
        let mut parts = offset[1..].split(':');
        let hours: i64 = parts.next()?.parse().ok()?;
        let minutes: i64 = parts.next().map_or(Some(0), |minutes| minutes.parse().ok())?;
        sign * (hours * 3600 + minutes * 60)
    };
    let mut time_parts = time.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let minute: i64 = time_parts.next()?.parse().ok()?;
    let (second, fraction) = match time_parts.next() {
        Some(seconds) => match seconds.split_once('.') {
            Some((whole, fraction)) => (whole.parse().ok()?, format!("{fraction:0<9}")[..9].parse::<i128>().ok()?),
            None => (seconds.parse().ok()?, 0),
        },
        None => (0, 0),
    };
    // Days from the civil date (Howard Hinnant's algorithm).
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset_seconds;
    Some(i128::from(seconds) * SECOND + fraction)
}
