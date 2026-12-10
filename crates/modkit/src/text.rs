//! Chat components: `Component`, `MutableComponent`, `Style`, `TextColor`, `ChatFormatting`, click and hover
//! events, and component contents. They build a [`Text`] tree that the server sends as it is.

use crate::class::JResult;
use crate::host::{ClickEvent, Content, Style, Text};
use crate::jdk::{self, Native, arg_str, boolean, string};
use crate::mc::{Mc, value};
use crate::rt::Rt;
use crate::value::{Array, Boxed, Kind, Obj, Value};

/// The legacy colours: name, `§` code and RGB.
const COLORS: [(&str, char, i32); 16] = [
    ("black", '0', 0x00_0000),
    ("dark_blue", '1', 0x00_00AA),
    ("dark_green", '2', 0x00_AA00),
    ("dark_aqua", '3', 0x00_AAAA),
    ("dark_red", '4', 0xAA_0000),
    ("dark_purple", '5', 0xAA_00AA),
    ("gold", '6', 0xFF_AA00),
    ("gray", '7', 0xAA_AAAA),
    ("dark_gray", '8', 0x55_5555),
    ("blue", '9', 0x55_55FF),
    ("green", 'a', 0x55_FF55),
    ("aqua", 'b', 0x55_FFFF),
    ("red", 'c', 0xFF_5555),
    ("light_purple", 'd', 0xFF_55FF),
    ("yellow", 'e', 0xFF_FF55),
    ("white", 'f', 0xFF_FFFF),
];

/// The decorations, after the colours in `ChatFormatting`'s order.
const FORMATS: [(&str, char); 6] = [("obfuscated", 'k'), ("bold", 'l'), ("strikethrough", 'm'), ("underline", 'n'), ("italic", 'o'), ("reset", 'r')];

pub fn formatting_ordinal(name: &str) -> i32 {
    COLORS.iter().position(|(color, _, _)| *color == name).or_else(|| FORMATS.iter().position(|(format, _)| *format == name).map(|index| index + COLORS.len())).map_or(-1, |index| index as i32)
}

fn formatting_names() -> impl Iterator<Item = &'static str> {
    COLORS.iter().map(|(name, _, _)| *name).chain(FORMATS.iter().map(|(name, _)| *name))
}

pub fn color_rgb(color: &str) -> Option<i32> {
    match color.strip_prefix('#') {
        Some(hex) => i32::from_str_radix(hex, 16).ok(),
        None => COLORS.iter().find(|(name, _, _)| *name == color).map(|(_, _, rgb)| *rgb),
    }
}

/// `TextColor.fromRgb`: a named colour when the value is one of the sixteen, as Minecraft serializes it.
pub fn color_name(rgb: i32) -> String {
    let rgb = rgb & 0xFF_FFFF;
    COLORS.iter().find(|(_, _, value)| *value == rgb).map_or_else(|| format!("#{rgb:06X}"), |(name, _, _)| (*name).to_owned())
}

pub fn text_of(rt: &mut Rt<'_>, value: &Value) -> Text {
    match value.r() {
        Some(obj) => match obj.as_mc() {
            Some(Mc::Component(text)) => text,
            _ => Text::literal(jdk::text_of(rt, &obj)),
        },
        None => Text::literal("null"),
    }
}

pub fn component(text: Text) -> Value {
    value(Mc::Component(text))
}

pub(crate) fn style_value(style: Style) -> Value {
    value(Mc::Style(style))
}

pub(crate) fn style_of(rt: &Rt<'_>, value: &Value) -> JResult<Style> {
    match value.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::Style(style)) => Ok(style),
        Some(_) => Ok(Style::default()),
        None => Err(rt.null_pointer()),
    }
}

/// Changes the component in place (components are mutable) and returns it, as `MutableComponent` methods do.
fn edit(rt: &Rt<'_>, args: &[Value], change: impl FnOnce(&mut Text)) -> JResult<Value> {
    let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
    if let Kind::Mc(Mc::Component(text)) = &mut *target.borrow_mut() {
        change(text);
    }
    Ok(args[0].clone())
}

fn formats_in(value: Option<&Value>) -> Vec<String> {
    let mut formats = Vec::new();
    if let Some(obj) = value.and_then(Value::r) {
        match &*obj.borrow() {
            Kind::Mc(Mc::Formatting(format)) => formats.push(format.clone()),
            Kind::Array(Array::Ref(_, items)) => formats.extend(items.iter().flatten().filter_map(|item| match item.as_mc() {
                Some(Mc::Formatting(format)) => Some(format),
                _ => None,
            })),
            _ => {}
        }
    }
    formats
}

/// A `Boolean` argument: `null` leaves the style field to inherit.
fn flag(value: Option<&Value>) -> Option<bool> {
    let obj = value.and_then(Value::r)?;
    match &*obj.borrow() {
        Kind::Boxed(Boxed::Bool(flag)) => Some(*flag),
        _ => None,
    }
}

fn color_argument(rt: &mut Rt<'_>, value: &Value) -> JResult<Option<String>> {
    Ok(match value {
        Value::I(rgb) => Some(color_name(*rgb)),
        Value::R(None) => None,
        other => match other.r().and_then(|obj| obj.as_mc()) {
            Some(Mc::Formatting(name)) => COLORS.iter().any(|(color, _, _)| *color == name).then_some(name),
            Some(Mc::TextColor(color)) => Some(color),
            _ => Some(jdk::text_of(rt, &other.r().ok_or_else(|| rt.null_pointer())?)),
        },
    })
}

/// Arguments of a translatable component: components stay components, anything else becomes its text.
fn translation_args(rt: &mut Rt<'_>, value: Option<&Value>) -> Vec<Text> {
    let items = match value.and_then(Value::r) {
        Some(obj) => match &*obj.borrow() {
            Kind::Array(array) => array.values(),
            _ => vec![Value::of(obj.clone())],
        },
        None => Vec::new(),
    };
    items.iter().map(|item| text_of(rt, item)).collect()
}

fn contents_class(content: &Content) -> &'static str {
    match content {
        Content::Literal(_) => "net/minecraft/network/chat/contents/PlainTextContents$LiteralContents",
        Content::Translatable { .. } => "net/minecraft/network/chat/contents/TranslatableContents",
        Content::Keybind(_) => "net/minecraft/network/chat/contents/KeybindContents",
    }
}

pub fn class_of(handle: &Mc) -> Option<&'static str> {
    Some(match handle {
        Mc::Style(_) => "net/minecraft/network/chat/Style",
        Mc::TextColor(_) => "net/minecraft/network/chat/TextColor",
        Mc::HoverEvent(_) => "net/minecraft/network/chat/HoverEvent$ShowText",
        Mc::ClickEvent(click) => match click.action.as_str() {
            "run_command" => "net/minecraft/network/chat/ClickEvent$RunCommand",
            "suggest_command" => "net/minecraft/network/chat/ClickEvent$SuggestCommand",
            "open_url" => "net/minecraft/network/chat/ClickEvent$OpenUrl",
            "copy_to_clipboard" => "net/minecraft/network/chat/ClickEvent$CopyToClipboard",
            "change_page" => "net/minecraft/network/chat/ClickEvent$ChangePage",
            _ => "net/minecraft/network/chat/ClickEvent",
        },
        Mc::Contents(content) => contents_class(content),
        _ => return None,
    })
}

pub fn supertypes(class: &str) -> Option<&'static [&'static str]> {
    Some(match class {
        "net/minecraft/network/chat/contents/PlainTextContents$LiteralContents" => &["net/minecraft/network/chat/contents/PlainTextContents"],
        "net/minecraft/network/chat/contents/PlainTextContents" | "net/minecraft/network/chat/contents/TranslatableContents" | "net/minecraft/network/chat/contents/KeybindContents" => &["net/minecraft/network/chat/ComponentContents"],
        "net/minecraft/network/chat/HoverEvent$ShowText" => &["net/minecraft/network/chat/HoverEvent"],
        class if class.starts_with("net/minecraft/network/chat/ClickEvent$") && class != "net/minecraft/network/chat/ClickEvent$Action" => &["net/minecraft/network/chat/ClickEvent"],
        _ => return None,
    })
}

pub fn get_static(class: &str, field: &str) -> Option<Value> {
    Some(match (class, field) {
        ("net/minecraft/network/chat/ComponentSerialization", "CODEC" | "FLAT_CODEC" | "OPTIONAL_STREAM_CODEC" | "STREAM_CODEC" | "TRUSTED_STREAM_CODEC" | "TRUSTED_CONTEXT_FREE_STREAM_CODEC") => value(Mc::Codec("component")),
        ("net/minecraft/network/chat/Style$Serializer", "CODEC" | "MAP_CODEC") => value(Mc::Codec("style")),
        // Other game codecs: a stand-in that mods can hold; using it reports what is missing.
        ("net/minecraft/core/UUIDUtil", "STRING_CODEC" | "LENIENT_CODEC" | "AUTHLIB_CODEC") => value(Mc::Codec(crate::mc::leak(format!("{class}.{field}")))),
        (class, "CODEC" | "STREAM_CODEC" | "DIRECT_CODEC" | "NETWORK_CODEC" | "MAP_CODEC") if class.starts_with("net/minecraft/") || class.starts_with("com/mojang/math/") => value(Mc::Codec(crate::mc::leak(format!("{class}.{field}")))),
        ("net/minecraft/network/chat/Style", "EMPTY") => style_value(Style::default()),
        ("net/minecraft/network/chat/CommonComponents", name) => component(match name {
            "EMPTY" => Text::default(),
            "SPACE" => Text::literal(" "),
            "NEW_LINE" => Text::literal("\n"),
            "ELLIPSIS" => Text::literal("..."),
            "GUI_DONE" => Text::translatable("gui.done", Vec::new()),
            "GUI_CANCEL" => Text::translatable("gui.cancel", Vec::new()),
            "GUI_YES" => Text::translatable("gui.yes", Vec::new()),
            "GUI_NO" => Text::translatable("gui.no", Vec::new()),
            "GUI_OK" => Text::translatable("gui.ok", Vec::new()),
            "GUI_BACK" => Text::translatable("gui.back", Vec::new()),
            "OPTION_ON" => Text::translatable("options.on", Vec::new()),
            "OPTION_OFF" => Text::translatable("options.off", Vec::new()),
            _ => return None,
        }),
        ("net/minecraft/network/chat/ClickEvent$Action", action) => value(Mc::MinecraftValue(match action {
            "OPEN_URL" => "open_url",
            "OPEN_FILE" => "open_file",
            "RUN_COMMAND" => "run_command",
            "SUGGEST_COMMAND" => "suggest_command",
            "CHANGE_PAGE" => "change_page",
            "COPY_TO_CLIPBOARD" => "copy_to_clipboard",
            _ => return None,
        })),
        _ => return None,
    })
}

#[allow(clippy::too_many_lines)]
pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        // Size-limited forms of the component codec: the same codec (the limit guards untrusted input).
        ("net/minecraft/network/chat/ComponentSerialization", "flatRestrictedCodec" | "flatCodec" | "restrictedCodec") => |_, _, _| Ok(value(Mc::Codec("component"))),
        // ---- components ----
        ("net/minecraft/network/chat/Component" | "net/minecraft/network/chat/MutableComponent", _) => match (name, descriptor) {
            ("literal" | "nullToEmpty", _) => |_, _, args| Ok(component(Text::literal(arg_str(args, 0).unwrap_or_default()))),
            ("translatable" | "translatableEscape", _) => |rt, _, args| {
                let key = arg_str(args, 0).unwrap_or_default();
                let args = translation_args(rt, args.get(1));
                Ok(component(Text::translatable(key, args)))
            },
            ("translatableWithFallback", _) => |rt, _, args| {
                let key = arg_str(args, 0).unwrap_or_default();
                let fallback = arg_str(args, 1);
                let args = translation_args(rt, args.get(2));
                Ok(component(Text { content: Content::Translatable { key, args, fallback }, ..Text::default() }))
            },
            ("keybind", _) => |_, _, args| Ok(component(Text { content: Content::Keybind(arg_str(args, 0).unwrap_or_default()), ..Text::default() })),
            ("empty", _) => |_, _, _| Ok(component(Text::default())),
            ("getString" | "toString", _) => |rt, _, args| Ok(string(text_of(rt, &args[0]).plain())),
            ("tryCollapseToString", _) => |rt, _, args| {
                let text = text_of(rt, &args[0]);
                Ok(match &text.content {
                    Content::Literal(literal) if text.siblings.is_empty() => string(literal.clone()),
                    _ => Value::null(),
                })
            },
            ("copy", _) => |rt, _, args| Ok(component(text_of(rt, &args[0]))),
            ("plainCopy", _) => |rt, _, args| Ok(component(Text { content: text_of(rt, &args[0]).content, ..Text::default() })),
            ("getVisualOrderText", _) => |rt, _, args| Ok(component(text_of(rt, &args[0]))),
            ("append", _) => |rt, _, args| {
                let more = text_of(rt, &args[1]);
                edit(rt, args, |text| text.siblings.push(more))
            },
            ("withStyle", "(Lnet/minecraft/network/chat/Style;)Lnet/minecraft/network/chat/MutableComponent;") => |rt, _, args| {
                let style = style_of(rt, &args[1])?;
                edit(rt, args, |text| text.style = style.over(&text.style))
            },
            ("withStyle", "(Ljava/util/function/UnaryOperator;)Lnet/minecraft/network/chat/MutableComponent;") => |rt, _, args| {
                let current = text_of(rt, &args[0]).style;
                let operator = args[1].r().ok_or_else(|| rt.null_pointer())?;
                let changed = rt.call_functional(&operator, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[style_value(current)])?;
                let style = style_of(rt, &changed)?;
                edit(rt, args, |text| text.style = style)
            },
            ("withStyle", _) => |rt, _, args| {
                let formats = formats_in(args.get(1));
                edit(rt, args, |text| {
                    for format in &formats {
                        text.style.apply_format(format);
                    }
                })
            },
            ("setStyle", _) => |rt, _, args| {
                let style = style_of(rt, &args[1])?;
                edit(rt, args, |text| text.style = style)
            },
            ("withColor", _) => |rt, _, args| {
                let color = Some(color_name(args[1].i()));
                edit(rt, args, |text| text.style.color = color)
            },
            ("getStyle", _) => |rt, _, args| Ok(style_value(text_of(rt, &args[0]).style)),
            ("getSiblings" | "toFlatList", _) => |rt, _, args| {
                let text = text_of(rt, &args[0]);
                Ok(jdk::new_list(text.siblings.into_iter().map(component).collect()))
            },
            ("getContents", _) => |rt, _, args| Ok(value(Mc::Contents(text_of(rt, &args[0]).content))),
            ("equals", _) => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),
            ("hashCode", _) => |rt, _, args| Ok(Value::I(jdk::string_hash(&text_of(rt, &args[0]).json()))),
            _ => return None,
        },
        ("net/minecraft/network/chat/ComponentUtils", "wrapInSquareBrackets") => |rt, _, args| Ok(component(Text::translatable("chat.square_brackets", vec![text_of(rt, &args[0])]))),
        ("net/minecraft/network/chat/ComponentUtils", "mergeStyles") => |rt, _, args| {
            let style = style_of(rt, &args[1])?;
            edit(rt, args, |text| text.style = text.style.over(&style))
        },
        ("net/minecraft/network/chat/ComponentUtils", "formatList") => |rt, _, args| {
            let items = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::List(items) | Kind::Set(items) => items.clone(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            let mut out = Text::default();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.siblings.push(Text::literal(", "));
                }
                let piece = match args.get(1).and_then(Value::r) {
                    Some(function) if !matches!(&*function.borrow(), Kind::Mc(Mc::Component(_))) => {
                        let produced = rt.call_functional(&function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", std::slice::from_ref(item))?;
                        text_of(rt, &produced)
                    }
                    _ => text_of(rt, item),
                };
                out.siblings.push(piece);
            }
            Ok(component(out))
        },

        // ---- contents ----
        ("net/minecraft/network/chat/contents/PlainTextContents" | "net/minecraft/network/chat/contents/PlainTextContents$LiteralContents", "text") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Contents(Content::Literal(text)) => Ok(string(text)),
            _ => Ok(string("")),
        },
        ("net/minecraft/network/chat/contents/TranslatableContents", "getKey") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Contents(Content::Translatable { key, .. }) => Ok(string(key)),
            _ => Ok(string("")),
        },
        ("net/minecraft/network/chat/contents/TranslatableContents", "getFallback") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Contents(Content::Translatable { fallback, .. }) => Ok(fallback.map_or_else(Value::null, string)),
            _ => Ok(Value::null()),
        },
        ("net/minecraft/network/chat/contents/TranslatableContents", "getArgs") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Contents(Content::Translatable { args, .. }) => Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), args.into_iter().map(|arg| Some(Obj::mc(Mc::Component(arg)))).collect()))))),
            _ => Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), Vec::new()))))),
        },
        ("net/minecraft/network/chat/contents/KeybindContents", "getName") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::Contents(Content::Keybind(key)) => Ok(string(key)),
            _ => Ok(string("")),
        },

        // ---- styles ----
        ("net/minecraft/network/chat/Style", _) => match (name, descriptor) {
            ("applyFormat", _) => |rt, _, args| {
                let mut style = style_of(rt, &args[0])?;
                for format in formats_in(args.get(1)) {
                    style.apply_format(&format);
                }
                Ok(style_value(style))
            },
            ("applyFormats", _) => |rt, _, args| {
                let mut style = style_of(rt, &args[0])?;
                for format in formats_in(args.get(1)) {
                    style.apply_format(&format);
                }
                Ok(style_value(style))
            },
            ("applyLegacyFormat", _) => |rt, _, args| {
                let mut style = style_of(rt, &args[0])?;
                for format in formats_in(args.get(1)) {
                    // A legacy colour code resets the decorations, as `§` codes do.
                    if COLORS.iter().any(|(color, _, _)| *color == format) {
                        style = Style { click: style.click, hover: style.hover, insertion: style.insertion, font: style.font, ..Style::default() };
                    }
                    style.apply_format(&format);
                }
                Ok(style_value(style))
            },
            ("withColor", _) => |rt, _, args| {
                let mut style = style_of(rt, &args[0])?;
                style.color = color_argument(rt, &args[1])?;
                Ok(style_value(style))
            },
            ("withBold", _) => |rt, _, args| style_with(rt, args, |style, value| style.bold = flag(Some(value))),
            ("withItalic", _) => |rt, _, args| style_with(rt, args, |style, value| style.italic = flag(Some(value))),
            ("withUnderlined", _) => |rt, _, args| style_with(rt, args, |style, value| style.underlined = flag(Some(value))),
            ("withStrikethrough", _) => |rt, _, args| style_with(rt, args, |style, value| style.strikethrough = flag(Some(value))),
            ("withObfuscated", _) => |rt, _, args| style_with(rt, args, |style, value| style.obfuscated = flag(Some(value))),
            ("withClickEvent", _) => |rt, _, args| style_with(rt, args, |style, value| {
                style.click = match value.r().and_then(|obj| obj.as_mc()) {
                    Some(Mc::ClickEvent(click)) => Some(click),
                    _ => None,
                }
            }),
            ("withHoverEvent", _) => |rt, _, args| style_with(rt, args, |style, value| {
                style.hover = match value.r().and_then(|obj| obj.as_mc()) {
                    Some(Mc::HoverEvent(text)) => Some(text),
                    _ => None,
                }
            }),
            ("withInsertion", _) => |rt, _, args| style_with(rt, args, |style, value| style.insertion = value.r().and_then(|obj| obj.as_str())),
            ("withFont", _) => |rt, _, args| style_with(rt, args, |style, value| style.font = value.r().and_then(|obj| obj.as_mc()).map(|handle| handle.text())),
            ("withShadowColor" | "withoutShadow", _) => |_, _, args| Ok(args[0].clone()),
            ("applyTo", _) => |rt, _, args| {
                let style = style_of(rt, &args[0])?;
                let parent = style_of(rt, &args[1])?;
                Ok(style_value(style.over(&parent)))
            },
            ("getColor", _) => |rt, _, args| Ok(style_of(rt, &args[0])?.color.map_or_else(Value::null, |color| value(Mc::TextColor(color)))),
            ("isBold", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.bold == Some(true))),
            ("isItalic", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.italic == Some(true))),
            ("isUnderlined", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.underlined == Some(true))),
            ("isStrikethrough", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.strikethrough == Some(true))),
            ("isObfuscated", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.obfuscated == Some(true))),
            ("isEmpty", _) => |rt, _, args| Ok(boolean(style_of(rt, &args[0])?.is_empty())),
            ("getClickEvent", _) => |rt, _, args| Ok(style_of(rt, &args[0])?.click.map_or_else(Value::null, |click| value(Mc::ClickEvent(click)))),
            ("getHoverEvent", _) => |rt, _, args| Ok(style_of(rt, &args[0])?.hover.map_or_else(Value::null, |text| value(Mc::HoverEvent(text)))),
            ("getInsertion", _) => |rt, _, args| Ok(style_of(rt, &args[0])?.insertion.map_or_else(Value::null, string)),
            ("equals", _) => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),
            _ => return None,
        },

        // ---- colours and formatting ----
        ("net/minecraft/network/chat/TextColor", "fromRgb") => |_, _, args| Ok(value(Mc::TextColor(color_name(args[0].i())))),
        ("net/minecraft/network/chat/TextColor", "fromLegacyFormat") => |rt, _, args| match crate::mc::handle_at(rt, args, 0)? {
            Mc::Formatting(name) if color_rgb(&name).is_some() => Ok(value(Mc::TextColor(name))),
            _ => Ok(Value::null()),
        },
        ("net/minecraft/network/chat/TextColor", "getValue") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::TextColor(color) => Ok(Value::I(color_rgb(&color).unwrap_or(0))),
            _ => Ok(Value::I(0)),
        },
        ("net/minecraft/network/chat/TextColor", "serialize" | "formatValue" | "toString") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::TextColor(color) => Ok(string(color)),
            _ => Ok(string("")),
        },
        ("net/minecraft/network/chat/TextColor", "parseColor") => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            let parsed = match text.strip_prefix('#') {
                Some(hex) => i32::from_str_radix(hex, 16).ok().map(color_name),
                None => color_rgb(&text).map(|_| text.clone()),
            };
            data_result(rt, parsed.map(|color| value(Mc::TextColor(color))), &format!("Invalid color name: {text}"))
        },
        ("net/minecraft/ChatFormatting", _) => match name {
            "getName" | "getSerializedName" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(string(name)),
                _ => Ok(string("")),
            },
            "name" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(string(name.to_uppercase())),
                _ => Ok(string("")),
            },
            "toString" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(string(format!("§{}", format_code(&name).unwrap_or('r')))),
                _ => Ok(string("")),
            },
            "ordinal" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(Value::I(formatting_ordinal(&name))),
                _ => Ok(Value::I(-1)),
            },
            "getColor" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(color_rgb(&name).map_or_else(Value::null, |rgb| Value::of(Obj::new(Kind::Boxed(Boxed::Int(rgb)))))),
                _ => Ok(Value::null()),
            },
            "isColor" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(boolean(color_rgb(&name).is_some())),
                _ => Ok(boolean(false)),
            },
            "isFormat" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(boolean(color_rgb(&name).is_none() && name != "reset")),
                _ => Ok(boolean(false)),
            },
            "getChar" => |rt, _, args| match crate::mc::this_handle(rt, args)? {
                Mc::Formatting(name) => Ok(Value::I(format_code(&name).map_or(0, |code| code as i32))),
                _ => Ok(Value::I(0)),
            },
            "getByName" => |_, _, args| {
                let wanted = arg_str(args, 0).unwrap_or_default().to_lowercase();
                Ok(formatting_names().find(|name| *name == wanted).map_or_else(Value::null, |name| value(Mc::Formatting(name.to_owned()))))
            },
            "getByCode" => |_, _, args| {
                let code = char::from_u32(args[0].i() as u32).unwrap_or_default().to_ascii_lowercase();
                Ok(formatting_names().find(|name| format_code(name) == Some(code)).map_or_else(Value::null, |name| value(Mc::Formatting(name.to_owned()))))
            },
            "getById" => |_, _, args| Ok(usize::try_from(args[0].i()).ok().and_then(|index| formatting_names().nth(index)).map_or_else(Value::null, |name| value(Mc::Formatting(name.to_owned())))),
            "values" => |_, _, _| Ok(Value::of(Obj::new(Kind::Array(Array::Ref("net/minecraft/ChatFormatting".to_owned(), formatting_names().map(|name| Some(Obj::mc(Mc::Formatting(name.to_owned())))).collect()))))),
            "stripFormatting" => |_, _, args| Ok(arg_str(args, 0).map_or_else(Value::null, |text| string(strip_formatting(&text)))),
            "getNames" => |_, _, _| Ok(jdk::new_list(formatting_names().map(string).collect())),
            _ => return None,
        },

        // ---- click and hover events ----
        ("net/minecraft/network/chat/ClickEvent$RunCommand", "<init>") => |rt, _, args| click(rt, args, "run_command"),
        ("net/minecraft/network/chat/ClickEvent$SuggestCommand", "<init>") => |rt, _, args| click(rt, args, "suggest_command"),
        ("net/minecraft/network/chat/ClickEvent$OpenUrl", "<init>") => |rt, _, args| click(rt, args, "open_url"),
        ("net/minecraft/network/chat/ClickEvent$CopyToClipboard", "<init>") => |rt, _, args| click(rt, args, "copy_to_clipboard"),
        ("net/minecraft/network/chat/ClickEvent$ChangePage", "<init>") => |rt, _, args| click(rt, args, "change_page"),
        ("net/minecraft/network/chat/ClickEvent", "<init>") => |rt, _, args| {
            // The pre-26 form: `new ClickEvent(Action, String)`.
            let action = match args[1].r().and_then(|obj| obj.as_mc()) {
                Some(Mc::MinecraftValue(action)) => action,
                _ => "run_command",
            };
            let text = args.get(2).cloned().unwrap_or_default();
            click(rt, &[args[0].clone(), text], action)
        },
        (owner, "command" | "url" | "value" | "uri" | "page" | "getValue") if owner.starts_with("net/minecraft/network/chat/ClickEvent") => |rt, descriptor, args| match crate::mc::this_handle(rt, args)? {
            Mc::ClickEvent(click) if descriptor.ends_with(")I") => Ok(Value::I(click.value.parse().unwrap_or(0))),
            Mc::ClickEvent(click) => Ok(string(click.value)),
            _ => Ok(Value::null()),
        },
        (owner, "action" | "getAction") if owner.starts_with("net/minecraft/network/chat/ClickEvent") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::ClickEvent(click) => Ok(value(Mc::MinecraftValue(crate::mc::leak(click.action)))),
            _ => Ok(Value::null()),
        },
        ("net/minecraft/network/chat/HoverEvent$ShowText", "<init>") => |rt, _, args| {
            let text = text_of(rt, &args[1]);
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            target.replace(Kind::Mc(Mc::HoverEvent(Box::new(text))));
            Ok(Value::Void)
        },
        ("net/minecraft/network/chat/HoverEvent" | "net/minecraft/network/chat/HoverEvent$ShowText", "value" | "getValue") => |rt, _, args| match crate::mc::this_handle(rt, args)? {
            Mc::HoverEvent(text) => Ok(component(*text)),
            _ => Ok(Value::null()),
        },
        ("java/net/URI", "create") => |_, _, args| Ok(args[0].clone()),
        ("java/net/URI", "<init>") => |rt, _, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            target.replace(Kind::Str(text));
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

fn style_with(rt: &mut Rt<'_>, args: &[Value], change: impl FnOnce(&mut Style, &Value)) -> JResult<Value> {
    let mut style = style_of(rt, &args[0])?;
    change(&mut style, args.get(1).unwrap_or(&Value::Void));
    Ok(style_value(style))
}

fn click(rt: &mut Rt<'_>, args: &[Value], action: &str) -> JResult<Value> {
    let text = match &args[1] {
        Value::I(page) => page.to_string(),
        other => other.r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default(),
    };
    let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
    target.replace(Kind::Mc(Mc::ClickEvent(ClickEvent { action: action.to_owned(), value: text })));
    Ok(Value::Void)
}

fn format_code(name: &str) -> Option<char> {
    COLORS.iter().find(|(color, _, _)| *color == name).map(|(_, code, _)| *code).or_else(|| FORMATS.iter().find(|(format, _)| *format == name).map(|(_, code)| *code))
}

/// `ChatFormatting.stripFormatting`: removes `§` codes.
pub fn strip_formatting(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// A DataFixerUpper `DataResult`, made by the converted library so the mod can use all of its methods.
pub fn data_result(rt: &mut Rt<'_>, result: Option<Value>, error: &str) -> JResult<Value> {
    match result {
        Some(found) => rt.invoke(crate::Call::Static, "com/mojang/serialization/DataResult", "success", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[found]),
        None => {
            // `DataResult.error(Supplier<String>)`: a supplier that gives the message.
            let message = string(error);
            let supplier = Value::of(Obj::new(Kind::Composite(crate::value::Composite::Constant(message))));
            rt.invoke(crate::Call::Static, "com/mojang/serialization/DataResult", "error", "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/DataResult;", &[supplier])
        }
    }
}

/// `toString` of the text handles.
pub fn handle_text(handle: &Mc) -> String {
    match handle {
        Mc::Formatting(name) => format!("§{}", format_code(name).unwrap_or('r')),
        Mc::TextColor(color) => color.clone(),
        Mc::Style(style) => format!("{style:?}"),
        Mc::ClickEvent(click) => format!("ClickEvent{{action={}, value='{}'}}", click.action, click.value),
        Mc::HoverEvent(text) => format!("ShowText[value={}]", text.plain()),
        Mc::Contents(Content::Literal(text)) => format!("literal{{{text}}}"),
        Mc::Contents(Content::Translatable { key, .. }) => format!("translation{{key='{key}'}}"),
        Mc::Contents(Content::Keybind(key)) => format!("keybind{{{key}}}"),
        _ => String::new(),
    }
}

