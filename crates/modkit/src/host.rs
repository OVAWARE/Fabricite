//! What converted mods can ask of the server. Calcite implements [`Host`] over its game; tests use a recording fake.

/// Chat text as mods build it: Minecraft's component tree. Siblings inherit the style of the component they were
/// appended to, as on the client.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    pub content: Content,
    pub style: Style,
    pub siblings: Vec<Text>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Literal(String),
    Translatable { key: String, args: Vec<Text>, fallback: Option<String> },
    Keybind(String),
}

impl Default for Content {
    fn default() -> Content {
        Content::Literal(String::new())
    }
}

/// A component's style. `None` inherits from the parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    /// A colour name (`red`) or `#RRGGBB`.
    pub color: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underlined: Option<bool>,
    pub strikethrough: Option<bool>,
    pub obfuscated: Option<bool>,
    pub click: Option<ClickEvent>,
    pub hover: Option<Box<Text>>,
    pub insertion: Option<String>,
    pub font: Option<String>,
}

/// What clicking text does: `action` is `run_command`, `suggest_command`, `open_url`, `copy_to_clipboard` or
/// `change_page`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClickEvent {
    pub action: String,
    pub value: String,
}

impl ClickEvent {
    /// The JSON/NBT field that carries the value for this action.
    pub fn field(&self) -> &'static str {
        match self.action.as_str() {
            "run_command" | "suggest_command" => "command",
            "open_url" => "url",
            "change_page" => "page",
            _ => "value",
        }
    }
}

impl Style {
    /// `Style.applyFormat`: a colour replaces the colour, a decoration turns on, `reset` clears everything.
    pub fn apply_format(&mut self, format: &str) {
        match format {
            "bold" => self.bold = Some(true),
            "italic" => self.italic = Some(true),
            "underline" => self.underlined = Some(true),
            "strikethrough" => self.strikethrough = Some(true),
            "obfuscated" => self.obfuscated = Some(true),
            "reset" => *self = Style::default(),
            color => self.color = Some(color.to_owned()),
        }
    }

    /// `Style.applyTo(parent)`: this style with unset fields taken from `parent`.
    pub fn over(&self, parent: &Style) -> Style {
        Style {
            color: self.color.clone().or_else(|| parent.color.clone()),
            bold: self.bold.or(parent.bold),
            italic: self.italic.or(parent.italic),
            underlined: self.underlined.or(parent.underlined),
            strikethrough: self.strikethrough.or(parent.strikethrough),
            obfuscated: self.obfuscated.or(parent.obfuscated),
            click: self.click.clone().or_else(|| parent.click.clone()),
            hover: self.hover.clone().or_else(|| parent.hover.clone()),
            insertion: self.insertion.clone().or_else(|| parent.insertion.clone()),
            font: self.font.clone().or_else(|| parent.font.clone()),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Style::default()
    }
}

impl Text {
    pub fn literal(text: impl Into<String>) -> Text {
        Text { content: Content::Literal(text.into()), ..Text::default() }
    }

    pub fn translatable(key: impl Into<String>, args: Vec<Text>) -> Text {
        Text { content: Content::Translatable { key: key.into(), args, fallback: None }, ..Text::default() }
    }

    /// The text without styles, as `Component.getString()` gives it. Translations are not looked up: a translatable
    /// component gives its fallback or its key, followed by its arguments.
    pub fn plain(&self) -> String {
        let mut out = String::new();
        self.write_plain(&mut out);
        out
    }

    fn write_plain(&self, out: &mut String) {
        match &self.content {
            Content::Literal(text) => out.push_str(text),
            Content::Translatable { key, args, fallback } => {
                out.push_str(fallback.as_deref().unwrap_or(key));
                for arg in args {
                    out.push(' ');
                    arg.write_plain(out);
                }
            }
            Content::Keybind(key) => out.push_str(key),
        }
        for sibling in &self.siblings {
            sibling.write_plain(out);
        }
    }

    /// The component as JSON text, for commands such as `tellraw`.
    pub fn json(&self) -> String {
        let mut fields = vec![match &self.content {
            Content::Literal(text) => format!("\"text\":{}", quote(text)),
            Content::Translatable { key, args, fallback } => {
                let mut field = format!("\"translate\":{}", quote(key));
                if let Some(fallback) = fallback {
                    field.push_str(&format!(",\"fallback\":{}", quote(fallback)));
                }
                if !args.is_empty() {
                    let args: Vec<String> = args.iter().map(Text::json).collect();
                    field.push_str(&format!(",\"with\":[{}]", args.join(",")));
                }
                field
            }
            Content::Keybind(key) => format!("\"keybind\":{}", quote(key)),
        }];
        let style = &self.style;
        if let Some(color) = &style.color {
            fields.push(format!("\"color\":{}", quote(color)));
        }
        for (flag, name) in [(style.bold, "bold"), (style.italic, "italic"), (style.underlined, "underlined"), (style.strikethrough, "strikethrough"), (style.obfuscated, "obfuscated")] {
            if let Some(flag) = flag {
                fields.push(format!("\"{name}\":{flag}"));
            }
        }
        if let Some(click) = &style.click {
            let value = if click.action == "change_page" { click.value.clone() } else { quote(&click.value) };
            fields.push(format!("\"click_event\":{{\"action\":{},\"{}\":{value}}}", quote(&click.action), click.field()));
        }
        if let Some(hover) = &style.hover {
            fields.push(format!("\"hover_event\":{{\"action\":\"show_text\",\"value\":{}}}", hover.json()));
        }
        if let Some(insertion) = &style.insertion {
            fields.push(format!("\"insertion\":{}", quote(insertion)));
        }
        if let Some(font) = &style.font {
            fields.push(format!("\"font\":{}", quote(font)));
        }
        if !self.siblings.is_empty() {
            let siblings: Vec<String> = self.siblings.iter().map(Text::json).collect();
            fields.push(format!("\"extra\":[{}]", siblings.join(",")));
        }
        format!("{{{}}}", fields.join(","))
    }
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

/// Who ran a mod's command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sender {
    Console,
    Player(u128),
}

/// A boss bar's look, as the client shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct BossBar {
    pub id: u128,
    pub name: Text,
    pub progress: f32,
    /// Index into pink, blue, red, green, yellow, purple, white.
    pub color: u8,
    /// Index into progress, notched_6, notched_10, notched_12, notched_20.
    pub overlay: u8,
    /// Darken screen 1, play boss music 2, create world fog 4.
    pub properties: u8,
}

/// A tab list packet: players added (with their full entry) or removed.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayerInfoPacket {
    Add(Vec<u128>),
    Remove(Vec<u128>),
}

/// A boss bar packet (`ClientboundBossEventPacket`).
#[derive(Clone, Debug, PartialEq)]
pub enum BossPacket {
    Add(BossBar),
    Remove(u128),
    Progress(u128, f32),
    Name(u128, Text),
    Style(u128, u8, u8),
    Properties(u128, u8),
}

/// A player's abilities (`Player.getAbilities()`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Abilities {
    pub invulnerable: bool,
    pub flying: bool,
    pub may_fly: bool,
    pub instabuild: bool,
    pub may_build: bool,
    pub flying_speed: f32,
    pub walking_speed: f32,
}

impl Default for Abilities {
    fn default() -> Abilities {
        Abilities { invulnerable: false, flying: false, may_fly: false, instabuild: false, may_build: true, flying_speed: 0.05, walking_speed: 0.1 }
    }
}

/// Settings of the running server, from `server.properties`.
#[derive(Clone, Debug)]
pub struct ServerInfo {
    pub motd: String,
    pub port: i32,
    pub max_players: i32,
    /// The world directory, such as `world`.
    pub level_name: String,
    pub hardcore: bool,
    pub online_mode: bool,
    pub enforce_whitelist: bool,
    pub white_list: bool,
    /// `survival`, `creative`, `adventure` or `spectator`.
    pub game_mode: String,
    /// `peaceful`, `easy`, `normal` or `hard`.
    pub difficulty: String,
    pub view_distance: i32,
    pub simulation_distance: i32,
    pub spawn_protection: i32,
    pub allow_flight: bool,
    pub dimensions: Vec<String>,
}

impl Default for ServerInfo {
    fn default() -> ServerInfo {
        ServerInfo {
            motd: "A Minecraft Server".to_owned(),
            port: 25565,
            max_players: 20,
            level_name: "world".to_owned(),
            hardcore: false,
            online_mode: true,
            enforce_whitelist: false,
            white_list: false,
            game_mode: "survival".to_owned(),
            difficulty: "easy".to_owned(),
            view_distance: 10,
            simulation_distance: 10,
            spawn_protection: 16,
            allow_flight: false,
            dimensions: vec!["minecraft:overworld".to_owned(), "minecraft:the_nether".to_owned(), "minecraft:the_end".to_owned()],
        }
    }
}

/// The server as converted mods see it. Every call runs on the server thread between ticks or inside one.
pub trait Host {
    fn log(&mut self, level: LogLevel, logger: &str, message: &str);
    fn players(&mut self) -> Vec<u128>;
    fn player_name(&mut self, player: u128) -> Option<String>;
    fn player_by_name(&mut self, name: &str) -> Option<u128>;
    /// Position and the dimension the player is in, such as `minecraft:overworld`.
    fn player_position(&mut self, player: u128) -> Option<([f64; 3], String)>;
    fn player_health(&mut self, player: u128) -> Option<f32>;
    fn tell(&mut self, player: u128, text: &Text, overlay: bool);
    fn broadcast(&mut self, text: &Text);
    fn reply(&mut self, sender: &Sender, text: &Text, failure: bool);
    /// Gives items and says whether all of them fit.
    fn give(&mut self, player: u128, item: &str, count: i32) -> bool;
    fn count_item(&mut self, player: u128, item: &str) -> i32;
    /// The block at a position, such as `minecraft:stone` (block state properties left out).
    fn block(&mut self, dimension: &str, position: [i32; 3]) -> String;
    fn set_block(&mut self, dimension: &str, position: [i32; 3], block: &str) -> bool;
    /// Runs a command as the server or a player, quietly, and returns its result.
    fn run_command(&mut self, sender: &Sender, command: &str) -> i32;
    fn tick_count(&mut self) -> i64;
    /// The operator permission level of whoever sent a command: 4 for the console.
    fn permission_level(&mut self, sender: &Sender) -> i32;
    fn day_time(&mut self, dimension: &str) -> i64;
    /// The world clock a dimension's day follows (`minecraft:overworld`), if it has one.
    fn default_clock(&mut self, dimension: &str) -> Option<String> {
        (dimension != "minecraft:the_nether").then(|| dimension.to_owned())
    }
    /// A world clock's total ticks.
    fn clock_ticks(&mut self, clock: &str) -> i64 {
        let _ = clock;
        0
    }
    fn set_clock_ticks(&mut self, clock: &str, ticks: i64) {
        let _ = (clock, ticks);
    }
    /// Moves a clock forward to the next time marker (`minecraft:day`): 0 when the clock has no such marker, 1 when
    /// it is already there, 2 when it moved.
    fn move_clock_to_marker(&mut self, clock: &str, marker: &str) -> u8 {
        let _ = (clock, marker);
        0
    }
    fn set_clock_paused(&mut self, clock: &str, paused: bool) {
        let _ = (clock, paused);
    }
    fn set_clock_rate(&mut self, clock: &str, rate: f32) {
        let _ = (clock, rate);
    }
    /// Whether it is day in a dimension (`Level.isBrightOutside`).
    fn is_bright_outside(&mut self, dimension: &str) -> bool {
        let time = self.day_time(dimension) % 24_000;
        dimension == "minecraft:overworld" && !(13_000..23_000).contains(&time)
    }
    fn server_info(&mut self) -> ServerInfo {
        ServerInfo::default()
    }
    /// Sends a tab list packet to a player.
    fn send_player_info(&mut self, player: u128, packet: &PlayerInfoPacket) {
        let _ = (player, packet);
    }
    /// Sends a boss bar packet to a player.
    fn send_boss_packet(&mut self, player: u128, packet: &BossPacket) {
        let _ = (player, packet);
    }
    /// Sets a player's health (clamped to its maximum).
    fn set_player_health(&mut self, player: u128, health: f32) {
        let _ = (player, health);
    }
    /// Sets a player's food level, saturation or exhaustion (each when given).
    fn set_player_food(&mut self, player: u128, level: Option<i32>, saturation: Option<f32>, exhaustion: Option<f32>) {
        let _ = (player, level, saturation, exhaustion);
    }
    /// A player's food: level, saturation and exhaustion.
    fn player_food(&mut self, player: u128) -> Option<(i32, f32, f32)> {
        self.player_health(player).map(|_| (20, 5.0, 0.0))
    }
    /// A player's game mode: survival, creative, adventure or spectator.
    fn player_game_mode(&mut self, player: u128) -> Option<String> {
        self.player_health(player).map(|_| "survival".to_owned())
    }
    /// A player's rotation: yaw (y rot), pitch (x rot) and head yaw, in degrees.
    fn player_rotation(&mut self, player: u128) -> Option<[f32; 3]> {
        let _ = player;
        None
    }
    /// A player's maximum health, if the player is online.
    fn player_max_health(&mut self, player: u128) -> Option<f32> {
        self.player_health(player).map(|_| 20.0)
    }
    /// A player's abilities, if the player is online.
    fn player_abilities(&mut self, player: u128) -> Option<Abilities> {
        let _ = player;
        None
    }
    /// Changes a player's abilities and tells their client (`Player.onUpdateAbilities`).
    fn set_player_abilities(&mut self, player: u128, abilities: Abilities) {
        let _ = (player, abilities);
    }
    /// A dimension's world border: centre x, centre z and size (the side length).
    fn world_border(&mut self, dimension: &str) -> (f64, f64, f64) {
        let _ = dimension;
        (0.0, 0.0, 59_999_968.0)
    }
}

impl Text {
    /// Reads chat text JSON, as Minecraft's component codec does: a string, an array (the first element with the rest
    /// as siblings) or an object.
    pub fn from_json(json: &serde_json::Value) -> Option<Text> {
        use serde_json::Value as J;
        match json {
            J::String(text) => Some(Text::literal(text.clone())),
            J::Number(number) => Some(Text::literal(number.to_string())),
            J::Bool(flag) => Some(Text::literal(flag.to_string())),
            J::Array(items) => {
                let mut items = items.iter();
                let mut first = Text::from_json(items.next()?)?;
                for item in items {
                    first.siblings.push(Text::from_json(item)?);
                }
                Some(first)
            }
            J::Object(fields) => {
                let content = if let Some(text) = fields.get("text") {
                    Content::Literal(match text {
                        J::String(text) => text.clone(),
                        other => other.to_string(),
                    })
                } else if let Some(J::String(key)) = fields.get("translate") {
                    let args = match fields.get("with") {
                        Some(J::Array(items)) => items.iter().filter_map(Text::from_json).collect(),
                        _ => Vec::new(),
                    };
                    let fallback = fields.get("fallback").and_then(J::as_str).map(str::to_owned);
                    Content::Translatable { key: key.clone(), args, fallback }
                } else if let Some(J::String(key)) = fields.get("keybind") {
                    Content::Keybind(key.clone())
                } else {
                    Content::Literal(String::new())
                };
                let flag = |name: &str| fields.get(name).and_then(J::as_bool);
                let click = fields.get("click_event").or_else(|| fields.get("clickEvent")).and_then(|event| {
                    let action = event.get("action")?.as_str()?.to_owned();
                    let value = ["command", "url", "page", "value"].iter().find_map(|field| event.get(*field)).map(|value| match value {
                        J::String(text) => text.clone(),
                        other => other.to_string(),
                    })?;
                    Some(ClickEvent { action, value })
                });
                let hover = fields.get("hover_event").or_else(|| fields.get("hoverEvent")).and_then(|event| {
                    if event.get("action")?.as_str()? != "show_text" {
                        return None;
                    }
                    Text::from_json(event.get("value").or_else(|| event.get("contents"))?).map(Box::new)
                });
                let style = Style {
                    color: fields.get("color").and_then(J::as_str).map(str::to_owned),
                    bold: flag("bold"),
                    italic: flag("italic"),
                    underlined: flag("underlined"),
                    strikethrough: flag("strikethrough"),
                    obfuscated: flag("obfuscated"),
                    click,
                    hover,
                    insertion: fields.get("insertion").and_then(J::as_str).map(str::to_owned),
                    font: fields.get("font").and_then(J::as_str).map(str::to_owned),
                };
                let siblings = match fields.get("extra") {
                    Some(J::Array(items)) => items.iter().filter_map(Text::from_json).collect(),
                    _ => Vec::new(),
                };
                Some(Text { content, style, siblings })
            }
            J::Null => None,
        }
    }
}
