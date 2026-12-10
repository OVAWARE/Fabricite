//! `java.util.regex`, and the `String` methods that take a regular expression, over `fancy-regex`.
//!
//! Java's syntax is translated where the two differ (`\Q...\E`, POSIX `\p{...}` classes, `\h`, `\R`, `\Z`,
//! flags), and replacement strings are expanded with Java's rules. Positions are reported in UTF-16 units, as
//! Java counts them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use fancy_regex::{Captures, Regex};

use crate::class::JResult;
use crate::jdk::{Native, arg_str, boolean, string, text_of};
use crate::rt::{Rt, Thrown};
use crate::value::{Array, Kind, Obj, Value};

pub const CASE_INSENSITIVE: i32 = 2;
pub const COMMENTS: i32 = 4;
pub const MULTILINE: i32 = 8;
pub const LITERAL: i32 = 16;
pub const DOTALL: i32 = 32;

pub struct Pattern {
    pub source: String,
    pub flags: i32,
    /// Finds matches anywhere.
    search: Regex,
    /// Matches the whole input only (`matches()`).
    whole: Regex,
    /// Matches at the start of the input only (`lookingAt()`).
    prefix: Regex,
    names: Vec<Option<String>>,
}

/// A `Matcher`, or a `MatchResult` frozen from one.
pub struct Matcher {
    pub pattern: Rc<Pattern>,
    pub text: String,
    /// Where the next `find` starts, in bytes.
    next: usize,
    /// The groups of the last match, in bytes.
    groups: Option<Vec<Option<(usize, usize)>>>,
    /// Where `appendReplacement` continues from, in bytes.
    append_at: usize,
}

thread_local! {
    static CACHE: RefCell<HashMap<(String, i32), Rc<Pattern>>> = RefCell::new(HashMap::new());
}

fn syntax_error(rt: &Rt<'_>, source: &str, error: &fancy_regex::Error) -> Thrown {
    rt.throwable("java/util/regex/PatternSyntaxException", Some(format!("{error} near index 0\n{source}")))
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        if "\\.+*?()|[]{}^$#&-~ ".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
}

fn posix_class(name: &str) -> Option<&'static str> {
    Some(match name {
        "Lower" | "javaLowerCase" => "a-z",
        "Upper" | "javaUpperCase" => "A-Z",
        "ASCII" => "\\x00-\\x7F",
        "Alpha" | "javaLetter" => "a-zA-Z",
        "Digit" | "javaDigit" => "0-9",
        "Alnum" | "javaLetterOrDigit" => "a-zA-Z0-9",
        "Punct" => "!-/:-@\\[-`{-~",
        "Graph" => "!-~",
        "Print" => " -~",
        "Blank" => " \\t",
        "Cntrl" => "\\x00-\\x1F\\x7F",
        "XDigit" => "0-9a-fA-F",
        "Space" | "javaWhitespace" => " \\t\\n\\x0B\\f\\r",
        _ => return None,
    })
}

/// Rewrites a Java pattern into `fancy-regex` syntax.
fn translate(source: &str, flags: i32) -> String {
    let mut out = String::new();
    if flags & CASE_INSENSITIVE != 0 {
        out.push_str("(?i)");
    }
    if flags & MULTILINE != 0 {
        out.push_str("(?m)");
    }
    if flags & DOTALL != 0 {
        out.push_str("(?s)");
    }
    if flags & COMMENTS != 0 {
        out.push_str("(?x)");
    }
    if flags & LITERAL != 0 {
        escape(source, &mut out);
        return out;
    }
    let chars: Vec<char> = source.chars().collect();
    let mut depth = 0usize; // character class nesting
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c == '\\' && at + 1 < chars.len() {
            let next = chars[at + 1];
            match next {
                'Q' => {
                    let rest: String = chars[at + 2..].iter().collect();
                    let (quoted, consumed) = match rest.find("\\E") {
                        Some(end) => (&rest[..end], end + 2),
                        None => (rest.as_str(), rest.len()),
                    };
                    escape(quoted, &mut out);
                    at += 2 + quoted.chars().count() + (consumed - quoted.len()).min(2);
                    continue;
                }
                'p' | 'P' if chars.get(at + 2) == Some(&'{') => {
                    let close = chars[at + 3..].iter().position(|c| *c == '}').map(|end| at + 3 + end);
                    if let Some(close) = close {
                        let name: String = chars[at + 3..close].iter().collect();
                        let name = name.strip_prefix("Is").filter(|rest| posix_class(rest).is_some()).unwrap_or(&name);
                        if let Some(class) = posix_class(name) {
                            match (depth > 0, next == 'P') {
                                (true, false) => out.push_str(class),
                                (_, negated) => {
                                    out.push_str(if negated { "[^" } else { "[" });
                                    out.push_str(class);
                                    out.push(']');
                                }
                            }
                            at = close + 1;
                            continue;
                        }
                        let block = match name {
                            "InCombiningDiacriticalMarks" => Some("\\x{0300}-\\x{036F}"),
                            "InBasicLatin" => Some("\\x{0000}-\\x{007F}"),
                            "InLatin1Supplement" | "InLatin-1Supplement" => Some("\\x{0080}-\\x{00FF}"),
                            "InLatinExtendedA" | "InLatinExtended-A" => Some("\\x{0100}-\\x{017F}"),
                            "InGreek" | "InGreekandCoptic" => Some("\\x{0370}-\\x{03FF}"),
                            "InCyrillic" => Some("\\x{0400}-\\x{04FF}"),
                            "InCJKUnifiedIdeographs" => Some("\\x{4E00}-\\x{9FFF}"),
                            "InHiragana" => Some("\\x{3040}-\\x{309F}"),
                            "InKatakana" => Some("\\x{30A0}-\\x{30FF}"),
                            "InGeneralPunctuation" => Some("\\x{2000}-\\x{206F}"),
                            "InPrivateUseArea" => Some("\\x{E000}-\\x{F8FF}"),
                            _ => None,
                        };
                        if let Some(range) = block {
                            match (depth > 0, next == 'P') {
                                (true, false) => out.push_str(range),
                                (_, negated) => {
                                    out.push_str(if negated { "[^" } else { "[" });
                                    out.push_str(range);
                                    out.push(']');
                                }
                            }
                            at = close + 1;
                            continue;
                        }
                        let unicode = match name {
                            "L" | "IsL" | "IsAlphabetic" | "Alphabetic" => Some("L"),
                            "Lu" | "IsUppercase" => Some("Lu"),
                            "Ll" | "IsLowercase" => Some("Ll"),
                            "N" | "Nd" | "IsDigit" => Some("Nd"),
                            "IsWhite_Space" | "IsWhiteSpace" => Some("White_Space"),
                            "IsPunctuation" => Some("P"),
                            _ => None,
                        };
                        if let Some(unicode) = unicode {
                            out.push('\\');
                            out.push(next);
                            out.push('{');
                            out.push_str(unicode);
                            out.push('}');
                            at = close + 1;
                            continue;
                        }
                    }
                }
                'h' => {
                    out.push_str(if depth > 0 { " \\t\\xA0\\u1680\\u180e\\u2000-\\u200a\\u202f\\u205f\\u3000" } else { "[ \\t\\xA0\\u1680\\u180e\\u2000-\\u200a\\u202f\\u205f\\u3000]" });
                    at += 2;
                    continue;
                }
                'R' if depth == 0 => {
                    out.push_str("(?:\\r\\n|[\\n\\x0B\\f\\r\\x85\\u2028\\u2029])");
                    at += 2;
                    continue;
                }
                'Z' if depth == 0 => {
                    out.push_str("(?=\\n?\\z)");
                    at += 2;
                    continue;
                }
                _ => {}
            }
            out.push(c);
            out.push(next);
            at += 2;
            continue;
        }
        match c {
            '[' => {
                // Java allows `[` unescaped inside a class only as a nested class (union); the rest pass through.
                depth += 1;
                out.push('[');
                if chars.get(at + 1) == Some(&'^') {
                    out.push('^');
                    at += 1;
                }
                if chars.get(at + 1) == Some(&']') {
                    out.push_str("\\]");
                    at += 1;
                }
            }
            ']' if depth > 0 => {
                depth -= 1;
                out.push(']');
            }
            '&' if depth > 0 && chars.get(at + 1) == Some(&'&') => {
                out.push_str("&&");
                at += 1;
            }
            '&' | '~' | '-' if depth > 0 && chars.get(at + 1) == Some(&c) => {
                out.push('\\');
                out.push(c);
            }
            other => out.push(other),
        }
        at += 1;
    }
    out
}

pub fn compile(rt: &Rt<'_>, source: &str, flags: i32) -> JResult<Rc<Pattern>> {
    let key = (source.to_owned(), flags);
    if let Some(found) = CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Ok(found);
    }
    let translated = translate(source, flags);
    let search = Regex::new(&translated).map_err(|error| syntax_error(rt, source, &error))?;
    let whole = Regex::new(&format!("\\A(?:{translated})\\z")).map_err(|error| syntax_error(rt, source, &error))?;
    let prefix = Regex::new(&format!("\\A(?:{translated})")).map_err(|error| syntax_error(rt, source, &error))?;
    let names = search.capture_names().map(|name| name.map(str::to_owned)).collect();
    let pattern = Rc::new(Pattern { source: source.to_owned(), flags, search, whole, prefix, names });
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() > 512 {
            cache.clear();
        }
        cache.insert(key, pattern.clone());
    });
    Ok(pattern)
}

fn engine_error(rt: &Rt<'_>, error: &fancy_regex::Error) -> Thrown {
    // Backtracking limits: Java would overflow its stack in the same situations.
    rt.throwable("java/lang/StackOverflowError", Some(error.to_string()))
}

fn spans(captures: &Captures<'_>) -> Vec<Option<(usize, usize)>> {
    (0..captures.len()).map(|index| captures.get(index).map(|found| (found.start(), found.end()))).collect()
}

fn units(text: &str, byte: usize) -> i32 {
    text[..byte.min(text.len())].encode_utf16().count() as i32
}

fn byte_at(text: &str, unit: i32) -> usize {
    let mut count = 0;
    for (byte, c) in text.char_indices() {
        if count >= unit.max(0) as usize {
            return byte;
        }
        count += c.len_utf16();
    }
    text.len()
}

/// Expands a Java replacement string (`$1`, `${name}`, `\$`) for one match.
fn expand(rt: &Rt<'_>, pattern: &Pattern, text: &str, groups: &[Option<(usize, usize)>], replacement: &str, out: &mut String) -> JResult<()> {
    let chars: Vec<char> = replacement.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        match chars[at] {
            '\\' => {
                at += 1;
                match chars.get(at) {
                    Some(c) => out.push(*c),
                    None => return Err(rt.throwable("java/lang/IllegalArgumentException", Some("character to be escaped is missing".to_owned()))),
                }
                at += 1;
            }
            '$' => {
                at += 1;
                let group = if chars.get(at) == Some(&'{') {
                    let close = chars[at..].iter().position(|c| *c == '}').map(|end| at + end);
                    let Some(close) = close else {
                        return Err(rt.throwable("java/lang/IllegalArgumentException", Some("named capturing group is missing trailing '}'".to_owned())));
                    };
                    let name: String = chars[at + 1..close].iter().collect();
                    at = close + 1;
                    pattern.names.iter().position(|candidate| candidate.as_deref() == Some(name.as_str())).ok_or_else(|| rt.throwable("java/lang/IllegalArgumentException", Some(format!("No group with name {{{name}}}"))))?
                } else {
                    let Some(first) = chars.get(at).and_then(|c| c.to_digit(10)) else {
                        return Err(rt.throwable("java/lang/IllegalArgumentException", Some("Illegal group reference".to_owned())));
                    };
                    let mut group = first as usize;
                    at += 1;
                    // Java takes more digits only while the number still names a group.
                    while let Some(digit) = chars.get(at).and_then(|c| c.to_digit(10)) {
                        let longer = group * 10 + digit as usize;
                        if longer >= groups.len() {
                            break;
                        }
                        group = longer;
                        at += 1;
                    }
                    group
                };
                match groups.get(group) {
                    Some(Some((start, end))) => out.push_str(&text[*start..*end]),
                    Some(None) => {}
                    None => return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("No group {group}")))),
                }
            }
            c => {
                out.push(c);
                at += 1;
            }
        }
    }
    Ok(())
}

pub fn split(rt: &Rt<'_>, pattern: &Pattern, text: &str, limit: i32) -> JResult<Vec<String>> {
    if text.is_empty() {
        return Ok(vec![String::new()]);
    }
    let mut parts = Vec::new();
    let mut index = 0;
    let mut matched = false;
    for found in pattern.search.find_iter(text) {
        let found = found.map_err(|error| engine_error(rt, &error))?;
        if limit > 0 && parts.len() as i32 >= limit - 1 {
            break;
        }
        if found.end() == 0 {
            // A zero-width match at the very start gives no leading empty string.
            continue;
        }
        parts.push(text[index..found.start()].to_owned());
        index = found.end();
        matched = true;
    }
    if !matched {
        return Ok(vec![text.to_owned()]);
    }
    parts.push(text[index..].to_owned());
    if limit == 0 {
        while parts.last().is_some_and(String::is_empty) {
            parts.pop();
        }
    }
    Ok(parts)
}

fn replace(rt: &mut Rt<'_>, pattern: &Rc<Pattern>, text: &str, replacement: &Value, all: bool) -> JResult<String> {
    let mut out = String::new();
    let mut last = 0;
    let mut position = 0;
    while position <= text.len() {
        let captures = pattern.search.captures_from_pos(text, position).map_err(|error| engine_error(rt, &error))?;
        let Some(captures) = captures else { break };
        let groups = spans(&captures);
        let (start, end) = groups[0].unwrap_or((position, position));
        out.push_str(&text[last..start]);
        match replacement.r() {
            Some(obj) if obj.as_str().is_some() => expand(rt, pattern, text, &groups, &obj.as_str().unwrap_or_default(), &mut out)?,
            Some(function) => {
                let result = Value::of(Obj::new(Kind::Matcher(Matcher { pattern: pattern.clone(), text: text.to_owned(), next: end, groups: Some(groups.clone()), append_at: 0 })));
                let produced = rt.call_functional(&function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[result])?;
                let produced = produced.r().map(|obj| text_of(rt, &obj)).unwrap_or_else(|| "null".to_owned());
                expand(rt, pattern, text, &groups, &produced, &mut out)?;
            }
            None => return Err(rt.null_pointer()),
        }
        last = end;
        if !all {
            break;
        }
        position = if end == start { next_char(text, end) } else { end };
    }
    out.push_str(&text[last.min(text.len())..]);
    Ok(out)
}

fn next_char(text: &str, at: usize) -> usize {
    text[at..].chars().next().map_or(text.len() + 1, |c| at + c.len_utf8())
}

fn pattern_value(pattern: Rc<Pattern>) -> Value {
    Value::of(Obj::new(Kind::Pattern(pattern)))
}

fn pattern_of(rt: &Rt<'_>, value: &Value) -> JResult<Rc<Pattern>> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Pattern(pattern) => Ok(pattern.clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a Pattern".to_owned()))),
    }
}

fn char_sequence(rt: &mut Rt<'_>, value: &Value) -> JResult<String> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    Ok(text_of(rt, &obj))
}

fn strings(parts: Vec<String>) -> Value {
    Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/String".to_owned(), parts.into_iter().map(|part| Some(Obj::string(part))).collect()))))
}

/// `String.matches`, `split`, `replaceAll` and `replaceFirst`.
pub fn string_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("matches", _) => |rt, _, args| {
            let text = char_sequence(rt, &args[0])?;
            let pattern = compile(rt, &arg_str(args, 1).unwrap_or_default(), 0)?;
            pattern.whole.is_match(&text).map(boolean).map_err(|error| engine_error(rt, &error))
        },
        ("split", _) => |rt, _, args| {
            let text = char_sequence(rt, &args[0])?;
            let pattern = compile(rt, &arg_str(args, 1).ok_or_else(|| rt.null_pointer())?, 0)?;
            let limit = args.get(2).map_or(0, Value::i);
            split(rt, &pattern, &text, limit).map(strings)
        },
        ("replaceAll", _) => |rt, _, args| string_replace(rt, args, true),
        ("replaceFirst", _) => |rt, _, args| string_replace(rt, args, false),
        _ => return None,
    };
    Some(native)
}

fn string_replace(rt: &mut Rt<'_>, args: &[Value], all: bool) -> JResult<Value> {
    let text = char_sequence(rt, &args[0])?;
    let pattern = compile(rt, &arg_str(args, 1).ok_or_else(|| rt.null_pointer())?, 0)?;
    replace(rt, &pattern, &text, &args[2], all).map(string)
}

fn matcher_replace(rt: &mut Rt<'_>, args: &[Value], all: bool) -> JResult<Value> {
    let (pattern, text) = with_matcher(rt, &args[0], |matcher| (matcher.pattern.clone(), matcher.text.clone()))?;
    replace(rt, &pattern, &text, &args[1], all).map(string)
}

fn position(rt: &mut Rt<'_>, args: &[Value], end: bool) -> JResult<Value> {
    let position = with_matcher(rt, &args[0], |matcher| -> JResult<i32> {
        let group = group_index(rt, matcher, args.get(1))?;
        Ok(span(rt, matcher, group)?.map_or(-1, |(start, stop)| units(&matcher.text, if end { stop } else { start })))
    })??;
    Ok(Value::I(position))
}

fn predicate(rt: &Rt<'_>, args: &[Value], whole: bool) -> JResult<Value> {
    let pattern = pattern_of(rt, &args[0])?;
    Ok(Value::of(Obj::new(Kind::Composite(crate::value::Composite::Matches(pattern, whole)))))
}

/// `Pattern.asPredicate()` and `asMatchPredicate()` when called.
pub fn test(rt: &mut Rt<'_>, pattern: &Pattern, whole: bool, value: &Value) -> JResult<bool> {
    let text = char_sequence(rt, value)?;
    let regex = if whole { &pattern.whole } else { &pattern.search };
    regex.is_match(&text).map_err(|error| engine_error(rt, &error))
}

pub fn pattern_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("compile", _) => |rt, _, args| {
            let source = arg_str(args, 0).ok_or_else(|| rt.null_pointer())?;
            compile(rt, &source, args.get(1).map_or(0, Value::i)).map(pattern_value)
        },
        ("quote", _) => |_, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            Ok(string(if text.contains("\\E") { format!("\\Q{}\\E", text.replace("\\E", "\\E\\\\E\\Q")) } else { format!("\\Q{text}\\E") }))
        },
        ("matches", _) => |rt, _, args| {
            let pattern = compile(rt, &arg_str(args, 0).ok_or_else(|| rt.null_pointer())?, 0)?;
            let text = char_sequence(rt, &args[1])?;
            pattern.whole.is_match(&text).map(boolean).map_err(|error| engine_error(rt, &error))
        },
        ("matcher", _) => |rt, _, args| {
            let pattern = pattern_of(rt, &args[0])?;
            let text = char_sequence(rt, &args[1])?;
            Ok(Value::of(Obj::new(Kind::Matcher(Matcher { pattern, text, next: 0, groups: None, append_at: 0 }))))
        },
        ("split", _) => |rt, _, args| {
            let pattern = pattern_of(rt, &args[0])?;
            let text = char_sequence(rt, &args[1])?;
            split(rt, &pattern, &text, args.get(2).map_or(0, Value::i)).map(strings)
        },
        ("splitAsStream", _) => |rt, _, args| {
            let pattern = pattern_of(rt, &args[0])?;
            let text = char_sequence(rt, &args[1])?;
            let parts = split(rt, &pattern, &text, 0)?;
            Ok(Value::of(Obj::new(Kind::Stream(parts.into_iter().map(string).collect()))))
        },
        ("pattern" | "toString", _) => |rt, _, args| Ok(string(pattern_of(rt, &args[0])?.source.clone())),
        ("flags", _) => |rt, _, args| Ok(Value::I(pattern_of(rt, &args[0])?.flags)),
        ("asPredicate", _) => |rt, _, args| predicate(rt, args, false),
        ("asMatchPredicate", _) => |rt, _, args| predicate(rt, args, true),
        _ => return None,
    };
    Some(native)
}

fn with_matcher<T>(rt: &Rt<'_>, value: &Value, use_it: impl FnOnce(&mut Matcher) -> T) -> JResult<T> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let mut kind = obj.borrow_mut();
    match &mut *kind {
        Kind::Matcher(matcher) => Ok(use_it(matcher)),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a Matcher".to_owned()))),
    }
}

fn group_index(rt: &Rt<'_>, matcher: &Matcher, value: Option<&Value>) -> JResult<usize> {
    match value {
        None => Ok(0),
        Some(Value::I(index)) => usize::try_from(*index).map_err(|_| rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("No group {index}")))),
        Some(other) => {
            let name = other.r().and_then(|obj| obj.as_str()).unwrap_or_default();
            matcher.pattern.names.iter().position(|candidate| candidate.as_deref() == Some(name.as_str())).ok_or_else(|| rt.throwable("java/lang/IllegalArgumentException", Some(format!("No group with name <{name}>"))))
        }
    }
}

fn span(rt: &Rt<'_>, matcher: &Matcher, group: usize) -> JResult<Option<(usize, usize)>> {
    let groups = matcher.groups.as_ref().ok_or_else(|| rt.throwable("java/lang/IllegalStateException", Some("No match found".to_owned())))?;
    groups.get(group).copied().ok_or_else(|| rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("No group {group}"))))
}

fn search(rt: &Rt<'_>, matcher: &mut Matcher, regex: Which) -> JResult<bool> {
    let pattern = matcher.pattern.clone();
    let captures = match regex {
        Which::Find => {
            if matcher.next > matcher.text.len() {
                matcher.groups = None;
                return Ok(false);
            }
            pattern.search.captures_from_pos(&matcher.text, matcher.next)
        }
        Which::Whole => pattern.whole.captures(&matcher.text),
        Which::Prefix => pattern.prefix.captures(&matcher.text),
    }
    .map_err(|error| engine_error(rt, &error))?;
    matcher.groups = captures.as_ref().map(spans);
    if let Some(Some((start, end))) = matcher.groups.as_ref().and_then(|groups| groups.first().copied()) {
        matcher.next = if end == start { next_char(&matcher.text, end) } else { end };
    }
    Ok(matcher.groups.is_some())
}

enum Which {
    Find,
    Whole,
    Prefix,
}

pub fn matcher_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("find", "()Z") => |rt, _, args| {
            let obj = args[0].clone();
            let found = with_matcher(rt, &obj, |matcher| search(rt, matcher, Which::Find))??;
            Ok(boolean(found))
        },
        ("find", _) => |rt, _, args| {
            let start = args[1].i();
            let found = with_matcher(rt, &args[0], |matcher| {
                matcher.next = byte_at(&matcher.text, start);
                search(rt, matcher, Which::Find)
            })??;
            Ok(boolean(found))
        },
        ("matches", _) => |rt, _, args| Ok(boolean(with_matcher(rt, &args[0], |matcher| search(rt, matcher, Which::Whole))??)),
        ("lookingAt", _) => |rt, _, args| Ok(boolean(with_matcher(rt, &args[0], |matcher| search(rt, matcher, Which::Prefix))??)),
        ("group", _) => |rt, _, args| {
            let found = with_matcher(rt, &args[0], |matcher| -> JResult<Option<String>> {
                let group = group_index(rt, matcher, args.get(1))?;
                Ok(span(rt, matcher, group)?.map(|(start, end)| matcher.text[start..end].to_owned()))
            })??;
            Ok(found.map_or_else(Value::null, string))
        },
        ("start", _) => |rt, _, args| position(rt, args, false),
        ("end", _) => |rt, _, args| position(rt, args, true),
        ("groupCount", _) => |rt, _, args| Ok(Value::I(with_matcher(rt, &args[0], |matcher| matcher.pattern.names.len() as i32 - 1)?)),
        ("hasMatch", _) => |rt, _, args| Ok(boolean(with_matcher(rt, &args[0], |matcher| matcher.groups.is_some())?)),
        ("hitEnd", _) => |rt, _, args| Ok(boolean(with_matcher(rt, &args[0], |matcher| matcher.next >= matcher.text.len())?)),
        ("reset", _) => |rt, _, args| {
            let text = match args.get(1) {
                Some(value) => Some(char_sequence(rt, value)?),
                None => None,
            };
            with_matcher(rt, &args[0], |matcher| {
                if let Some(text) = text {
                    matcher.text = text;
                }
                matcher.next = 0;
                matcher.groups = None;
                matcher.append_at = 0;
            })?;
            Ok(args[0].clone())
        },
        ("usePattern", _) => |rt, _, args| {
            let pattern = pattern_of(rt, &args[1])?;
            with_matcher(rt, &args[0], |matcher| {
                matcher.pattern = pattern;
                matcher.groups = None;
            })?;
            Ok(args[0].clone())
        },
        ("pattern", _) => |rt, _, args| Ok(pattern_value(with_matcher(rt, &args[0], |matcher| matcher.pattern.clone())?)),
        ("toMatchResult", _) => |rt, _, args| {
            let frozen = with_matcher(rt, &args[0], |matcher| Matcher { pattern: matcher.pattern.clone(), text: matcher.text.clone(), next: matcher.next, groups: matcher.groups.clone(), append_at: 0 })?;
            Ok(Value::of(Obj::new(Kind::Matcher(frozen))))
        },
        ("replaceAll", _) => |rt, _, args| matcher_replace(rt, args, true),
        ("replaceFirst", _) => |rt, _, args| matcher_replace(rt, args, false),
        ("results", _) => |rt, _, args| {
            let mut results = Vec::new();
            loop {
                let found = with_matcher(rt, &args[0], |matcher| -> JResult<Option<Matcher>> {
                    Ok(search(rt, matcher, Which::Find)?.then(|| Matcher { pattern: matcher.pattern.clone(), text: matcher.text.clone(), next: matcher.next, groups: matcher.groups.clone(), append_at: 0 }))
                })??;
                match found {
                    Some(result) => results.push(Value::of(Obj::new(Kind::Matcher(result)))),
                    None => break,
                }
            }
            Ok(Value::of(Obj::new(Kind::Stream(results))))
        },
        ("appendReplacement", _) => |rt, _, args| {
            let replacement = arg_str(args, 2).ok_or_else(|| rt.null_pointer())?;
            let piece = with_matcher(rt, &args[0], |matcher| -> JResult<String> {
                let groups = matcher.groups.clone().ok_or_else(|| rt.throwable("java/lang/IllegalStateException", Some("No match available".to_owned())))?;
                let (start, end) = groups[0].unwrap_or_default();
                let mut out = matcher.text[matcher.append_at.min(start)..start].to_owned();
                expand(rt, &matcher.pattern, &matcher.text, &groups, &replacement, &mut out)?;
                matcher.append_at = end;
                Ok(out)
            })??;
            append_to(rt, &args[1], &piece)?;
            Ok(args[0].clone())
        },
        ("appendTail", _) => |rt, _, args| {
            let piece = with_matcher(rt, &args[0], |matcher| matcher.text[matcher.append_at.min(matcher.text.len())..].to_owned())?;
            append_to(rt, &args[1], &piece)?;
            Ok(args[1].clone())
        },
        _ => return None,
    };
    Some(native)
}

fn append_to(rt: &Rt<'_>, target: &Value, piece: &str) -> JResult<()> {
    let obj = target.r().ok_or_else(|| rt.null_pointer())?;
    if let Kind::Builder(text) = &mut *obj.borrow_mut() {
        text.push_str(piece);
    }
    Ok(())
}


/// `text.replaceAll(pattern, replacement)` for Rust callers.
pub fn replace_all_text(rt: &mut Rt<'_>, pattern: &Rc<Pattern>, text: &str, replacement: &str) -> JResult<String> {
    replace(rt, pattern, text, &string(replacement), true)
}
