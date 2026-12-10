//! Java mods converted to Rust by calcite-modport, running inside the game.
//!
//! The mods compiled into this binary (the `calcite-mods` crate) start with the server, hear game events through
//! [`Game::fire_mods`], own the commands they registered, and have their mixins aimed at vanilla methods run at the
//! sites Calcite marks with [`Game::mixin_site`]. Everything they ask of the server goes through [`GameHost`].

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use calcite_data::BlockState;
use calcite_modkit::events::{self, GameEvent};
use calcite_modkit::host::{Host, LogLevel, Sender, Text as ModText};
use calcite_modkit::mixin::{self, Outcome, Point};
use calcite_modkit::{ModState, Value};
use calcite_nbt::Tag;

use super::commands::{CommandSource, Origin};
use super::play::PlayListener;
use super::text::Text;
use super::undelivered::SystemChat;
use super::{Game, Listener};
use crate::log;
use crate::messages::ConnectionId;

pub struct ConvertedMods {
    state: Option<Box<ModState>>,
}

impl ConvertedMods {
    pub fn load() -> ConvertedMods {
        let defs = calcite_mods::all();
        ConvertedMods { state: (!defs.is_empty()).then(|| Box::new(ModState::new(defs))) }
    }

    pub fn present(&self) -> bool {
        self.state.is_some()
    }

    fn listens(&self, key: &str) -> bool {
        self.state.as_ref().is_some_and(|state| state.listeners.contains_key(key))
    }
}

/// A converted mod's data pack: the `data/` files of its jar, as Fabric loads each mod's resources as a built-in
/// pack.
pub struct ModDataPack {
    pub id: &'static str,
    pub name: &'static str,
    pub files: Vec<calcite_data::PackFile>,
}

/// The data packs of the converted mods (libraries have none), each mod's files sorted by namespace and path as the
/// pack system looks them up. Non-text files (structure templates) are left out.
pub fn mod_data_packs() -> &'static [ModDataPack] {
    static PACKS: std::sync::OnceLock<Vec<ModDataPack>> = std::sync::OnceLock::new();
    PACKS.get_or_init(|| {
        calcite_mods::all()
            .into_iter()
            .filter(|def| !def.id.starts_with("library:"))
            .filter_map(|def| {
                let mut files: Vec<calcite_data::PackFile> = def
                    .resources
                    .iter()
                    .filter_map(|(path, bytes)| {
                        let (namespace, path) = path.strip_prefix("data/")?.split_once('/')?;
                        let text = std::str::from_utf8(bytes).ok()?;
                        Some(calcite_data::PackFile { namespace, path, text })
                    })
                    .collect();
                files.sort_by(|a, b| (a.namespace, a.path).cmp(&(b.namespace, b.path)));
                (!files.is_empty()).then_some(ModDataPack { id: def.id, name: def.name, files })
            })
            .collect()
    })
}

/// Whether a mod is present, for Fabric's `fabric:all_mods_loaded` and `fabric:any_mods_loaded`: a converted mod,
/// or something Calcite itself provides (the game, Fabric Loader and Fabric API's modules).
fn mod_loaded(id: &str) -> bool {
    matches!(id, "minecraft" | "java" | "fabricloader" | "fabric-api" | "fabric")
        || id.starts_with("fabric-")
        || calcite_mods::all().iter().any(|def| def.id == id)
}

/// Fabric API's resource conditions (`fabric:load_conditions`): a JSON file whose conditions do not all hold is not
/// loaded. Applied as the files are listed for a data load (`packs::resources`), as Fabric applies them as the
/// game's loaders read their JSON.
pub fn load_conditions_hold(text: &str) -> bool {
    let Some(conditions) = conditions_of(text) else {
        return true;
    };
    match conditions {
        serde_json::Value::Array(conditions) => conditions.iter().all(condition_holds),
        condition => condition_holds(&condition),
    }
}

const CONDITIONS_KEY: &str = "fabric:load_conditions";

fn conditions_of(text: &str) -> Option<serde_json::Value> {
    if !text.contains(CONDITIONS_KEY) {
        return None;
    }
    match serde_json::from_str::<serde_json::Value>(text) {
        Ok(serde_json::Value::Object(mut file)) => file.remove(CONDITIONS_KEY),
        _ => None,
    }
}

/// What the conditions mods registered themselves came to, by the condition's JSON: decided by the mods' own code
/// once they have started (`Game::decide_mod_conditions`). One not decided yet holds, as Fabric keeps a file whose
/// condition it cannot read.
static MOD_CONDITIONS: std::sync::RwLock<Vec<(String, bool)>> = std::sync::RwLock::new(Vec::new());

fn builtin_condition(id: &str) -> bool {
    id.starts_with("fabric:")
}

fn condition_holds(condition: &serde_json::Value) -> bool {
    let strings = |key: &str| -> Vec<&str> { condition.get(key).and_then(serde_json::Value::as_array).map(|values| values.iter().filter_map(serde_json::Value::as_str).collect()).unwrap_or_default() };
    let nested = |key: &str| -> Vec<&serde_json::Value> { condition.get(key).and_then(serde_json::Value::as_array).map(|values| values.iter().collect()).unwrap_or_default() };
    match condition.get("condition").and_then(serde_json::Value::as_str).unwrap_or_default() {
        "fabric:all_mods_loaded" => strings("values").into_iter().all(mod_loaded),
        "fabric:any_mods_loaded" => strings("values").into_iter().any(mod_loaded),
        "fabric:not" => !condition.get("value").is_some_and(condition_holds),
        "fabric:and" => nested("values").into_iter().all(condition_holds),
        "fabric:or" => nested("values").into_iter().any(condition_holds),
        "fabric:true" => true,
        "fabric:registry_contains" => {
            let registry = condition.get("registry").and_then(serde_json::Value::as_str).unwrap_or("minecraft:item");
            let registry = if registry.contains(':') { registry.to_owned() } else { format!("minecraft:{registry}") };
            strings("values").into_iter().all(|entry| {
                let entry = if entry.contains(':') { entry.to_owned() } else { format!("minecraft:{entry}") };
                calcite_data::registry(&registry).is_none_or(|known| known.id_of(&entry).is_some())
            })
        }
        // Tags and feature flags are only known once the packs load.
        id if builtin_condition(id) => true,
        _ => {
            let key = condition.to_string();
            MOD_CONDITIONS.read().map_or(true, |decided| decided.iter().find(|(known, _)| *known == key).is_none_or(|(_, holds)| *holds))
        }
    }
}

/// The conditions of mod-registered types in a file's conditions, nested ones included.
fn mod_conditions(condition: &serde_json::Value, out: &mut Vec<serde_json::Value>) {
    match condition {
        serde_json::Value::Array(items) => items.iter().for_each(|item| mod_conditions(item, out)),
        serde_json::Value::Object(fields) => match fields.get("condition").and_then(serde_json::Value::as_str) {
            Some(id) if builtin_condition(id) => {
                fields.values().for_each(|value| mod_conditions(value, out));
            }
            Some(_) if !out.contains(condition) => out.push(condition.clone()),
            _ => {}
        },
        _ => {}
    }
}

fn mod_text_tag(text: &ModText, failure: bool) -> Tag {
    if failure {
        // Command failures are red unless the mod chose a colour.
        let mut styled = text.clone();
        styled.style.color = styled.style.color.or_else(|| Some("red".to_owned()));
        return component_tag(&styled);
    }
    component_tag(text)
}

/// A mod's component as the text NBT the client reads.
fn component_tag(text: &ModText) -> Tag {
    use calcite_modkit::host::Content;
    let mut out = match &text.content {
        Content::Literal(literal) => Text::literal(literal),
        Content::Translatable { key, args, fallback } => {
            let text = Text::translatable(key, args.iter().map(component_tag).collect());
            match fallback {
                Some(fallback) => text.fallback(fallback),
                None => text,
            }
        }
        Content::Keybind(key) => Text::keybind(key),
    };
    let style = &text.style;
    if let Some(color) = &style.color {
        out = out.color(color);
    }
    for (flag, name) in [(style.bold, "bold"), (style.italic, "italic"), (style.underlined, "underlined"), (style.strikethrough, "strikethrough"), (style.obfuscated, "obfuscated")] {
        if let Some(flag) = flag {
            out = out.flag(name, flag);
        }
    }
    if let Some(click) = &style.click {
        out = out.click(&click.action, click.field(), &click.value);
    }
    if let Some(hover) = &style.hover {
        out = out.hover_text(component_tag(hover));
    }
    if let Some(insertion) = &style.insertion {
        out = out.insertion(insertion);
    }
    if let Some(font) = &style.font {
        out = out.font(font);
    }
    for sibling in &text.siblings {
        out = out.append(component_tag(sibling));
    }
    out.into_tag()
}

/// The server as converted mods see it, for the length of one call into them.
pub struct GameHost<'a> {
    game: &'a mut Game,
}

impl GameHost<'_> {
    fn connection(&self, player: u128) -> Option<ConnectionId> {
        self.game.in_game().find(|(_, listener)| listener.uuid() == player).map(|(id, _)| id)
    }

    fn player(&self, player: u128) -> Option<&PlayListener> {
        self.game.in_game().find(|(_, listener)| listener.uuid() == player).map(|(_, listener)| listener)
    }

    fn level_index(&self, dimension: &str) -> usize {
        self.game.shared.world.levels.iter().position(|level| level.name == dimension).unwrap_or(0)
    }

    fn quiet_command(&mut self, command: &str) {
        let mut source = CommandSource::console(&self.game.shared.world);
        source.silent = true;
        self.game.perform_command(Rc::new(source), command);
    }
}

impl Host for GameHost<'_> {
    fn log(&mut self, level: LogLevel, logger: &str, message: &str) {
        let line = if logger == "STDOUT" { message.to_owned() } else { format!("[{logger}] {message}") };
        match level {
            LogLevel::Error => log::error(&line),
            LogLevel::Warn => log::warn(&line),
            LogLevel::Info => log::info(&line),
            LogLevel::Debug => {}
        }
    }

    fn players(&mut self) -> Vec<u128> {
        self.game.in_game().map(|(_, listener)| listener.uuid()).collect()
    }

    fn player_name(&mut self, player: u128) -> Option<String> {
        self.player(player).map(|listener| listener.profile.name.clone())
    }

    fn player_by_name(&mut self, name: &str) -> Option<u128> {
        self.game.in_game().find(|(_, listener)| listener.profile.name.eq_ignore_ascii_case(name)).map(|(_, listener)| listener.uuid())
    }

    fn player_position(&mut self, player: u128) -> Option<([f64; 3], String)> {
        let listener = self.player(player)?;
        Some((listener.position(), self.game.shared.world.levels[listener.level_index()].name.clone()))
    }

    fn player_food(&mut self, player: u128) -> Option<(i32, f32, f32)> {
        self.player(player).map(PlayListener::food_for_mods)
    }

    fn player_game_mode(&mut self, player: u128) -> Option<String> {
        let mode = self.player(player)?.game_mode;
        Some(["survival", "creative", "adventure", "spectator"].get(usize::from(mode)).copied().unwrap_or("survival").to_owned())
    }

    fn player_rotation(&mut self, player: u128) -> Option<[f32; 3]> {
        let listener = self.player(player)?;
        let [yaw, pitch] = listener.rotation();
        Some([yaw, pitch, listener.head_yaw()])
    }

    fn player_abilities(&mut self, player: u128) -> Option<calcite_modkit::host::Abilities> {
        self.player(player).map(PlayListener::abilities_for_mods)
    }

    fn set_player_abilities(&mut self, player: u128, abilities: calcite_modkit::host::Abilities) {
        if let Some(id) = self.connection(player) {
            self.game.set_player_abilities(id, abilities);
        }
    }

    fn player_max_health(&mut self, player: u128) -> Option<f32> {
        self.player(player).map(PlayListener::maximum_health)
    }

    fn player_health(&mut self, player: u128) -> Option<f32> {
        self.player(player).map(PlayListener::current_health)
    }

    fn set_player_health(&mut self, player: u128, health: f32) {
        if let Some(id) = self.connection(player) {
            self.game.with_player_for_mods(id, |listener| listener.set_health_from_mods(health));
        }
    }

    fn set_player_food(&mut self, player: u128, level: Option<i32>, saturation: Option<f32>, exhaustion: Option<f32>) {
        if let Some(id) = self.connection(player) {
            self.game.with_player_for_mods(id, |listener| listener.set_food_from_mods(level, saturation, exhaustion));
        }
    }

    fn send_player_info(&mut self, player: u128, packet: &calcite_modkit::host::PlayerInfoPacket) {
        use calcite_modkit::host::PlayerInfoPacket;
        let Some(id) = self.connection(player) else {
            return;
        };
        let bytes = match packet {
            PlayerInfoPacket::Add(players) => {
                let listeners: Vec<&PlayListener> = players.iter().filter_map(|player| self.player(*player)).collect();
                let entries: Vec<_> = listeners.iter().map(|listener| listener.entry()).collect();
                match calcite_protocol::play::player_info_add(&entries) {
                    Ok(bytes) => bytes,
                    Err(_) => return,
                }
            }
            PlayerInfoPacket::Remove(players) => calcite_protocol::play::player_info_remove(players),
        };
        if let Some(peer) = self.game.peers.get(&id) {
            super::send(&peer.commands, bytes);
        }
    }

    fn send_boss_packet(&mut self, player: u128, packet: &calcite_modkit::host::BossPacket) {
        use calcite_modkit::host::BossPacket;
        use calcite_protocol::play;
        let Some(id) = self.connection(player) else {
            return;
        };
        let bytes = match packet {
            BossPacket::Add(bar) => {
                let name = component_tag(&bar.name);
                let look = play::BossBarLook { name: &name, progress: bar.progress, color: i32::from(bar.color), overlay: i32::from(bar.overlay), properties: bar.properties };
                play::add_boss_bar(bar.id, &look)
            }
            BossPacket::Remove(bar) => play::remove_boss_bar(*bar),
            BossPacket::Progress(bar, progress) => play::boss_bar_progress(*bar, *progress),
            BossPacket::Name(bar, name) => play::boss_bar_name(*bar, &component_tag(name)),
            BossPacket::Style(bar, color, overlay) => play::boss_bar_style(*bar, i32::from(*color), i32::from(*overlay)),
            BossPacket::Properties(bar, properties) => play::boss_bar_properties(*bar, *properties),
        };
        if let Some(peer) = self.game.peers.get(&id) {
            super::send(&peer.commands, bytes);
        }
    }

    fn tell(&mut self, player: u128, text: &ModText, overlay: bool) {
        if let Some(id) = self.connection(player) {
            self.game.send_system_chat(id, &SystemChat::new(&mod_text_tag(text, false), overlay));
        }
    }

    fn broadcast(&mut self, text: &ModText) {
        self.game.broadcast_system_message(&mod_text_tag(text, false));
    }

    fn reply(&mut self, sender: &Sender, text: &ModText, failure: bool) {
        match sender {
            Sender::Console => {
                if failure {
                    log::warn(&text.plain());
                } else {
                    log::info(&text.plain());
                }
            }
            Sender::Player(player) => {
                if let Some(id) = self.connection(*player) {
                    self.game.send_system_chat(id, &SystemChat::new(&mod_text_tag(text, failure), false));
                }
            }
        }
    }

    fn give(&mut self, player: u128, item: &str, count: i32) -> bool {
        let Some(name) = self.player_name(player) else {
            return false;
        };
        self.quiet_command(&format!("give {name} {item} {count}"));
        true
    }

    fn count_item(&mut self, player: u128, item: &str) -> i32 {
        self.player(player).map_or(0, |listener| listener.count_of(item))
    }

    fn block(&mut self, dimension: &str, position: [i32; 3]) -> String {
        let level = self.level_index(dimension);
        let state: BlockState = self.game.shared.world.block_state(level, position);
        state.block().name().to_owned()
    }

    fn set_block(&mut self, dimension: &str, [x, y, z]: [i32; 3], block: &str) -> bool {
        self.quiet_command(&format!("execute in {dimension} run setblock {x} {y} {z} {block}"));
        true
    }

    fn run_command(&mut self, sender: &Sender, command: &str) -> i32 {
        let source = match sender {
            Sender::Console => Some(Rc::new(CommandSource::console(&self.game.shared.world))),
            Sender::Player(player) => self.connection(*player).and_then(|id| self.game.player_source(id)),
        };
        if let Some(source) = source {
            self.game.perform_command(source, command);
        }
        1
    }

    fn tick_count(&mut self) -> i64 {
        self.game.tick_count as i64
    }

    fn day_time(&mut self, dimension: &str) -> i64 {
        match self.default_clock(dimension) {
            Some(clock) => self.clock_ticks(&clock),
            None => 0,
        }
    }

    fn default_clock(&mut self, dimension: &str) -> Option<String> {
        let level = self.level_index(dimension);
        self.game.shared.world.levels.get(level)?.dimension_type.default_clock.map(str::to_owned)
    }

    fn clock_ticks(&mut self, clock: &str) -> i64 {
        let clocks = &self.game.shared.world.clocks;
        clocks.id_of(clock).map_or(0, |id| clocks.state(id).total_ticks)
    }

    fn set_clock_ticks(&mut self, clock: &str, ticks: i64) {
        if let Some(id) = self.game.shared.world.clocks.id_of(clock) {
            self.game.modify_clock(id, |state| {
                state.total_ticks = ticks.max(0);
                state.partial_tick = 0.0;
            });
        }
    }

    fn move_clock_to_marker(&mut self, clock: &str, marker: &str) -> u8 {
        let Some(id) = self.game.shared.world.clocks.id_of(clock) else {
            return 0;
        };
        match self.game.move_to_time_marker(id, marker) {
            super::clocks::MoveResult::NoTimeMarkerFound => 0,
            super::clocks::MoveResult::NotMoved => 1,
            super::clocks::MoveResult::Moved => 2,
        }
    }

    fn set_clock_paused(&mut self, clock: &str, paused: bool) {
        if let Some(id) = self.game.shared.world.clocks.id_of(clock) {
            self.game.modify_clock(id, |state| state.paused = paused);
        }
    }

    fn set_clock_rate(&mut self, clock: &str, rate: f32) {
        if let Some(id) = self.game.shared.world.clocks.id_of(clock) {
            self.game.modify_clock(id, |state| state.rate = rate);
        }
    }

    fn is_bright_outside(&mut self, dimension: &str) -> bool {
        let level = self.level_index(dimension);
        self.game.shared.world.levels.get(level).is_some_and(|level| level.is_bright_outside())
    }

    fn server_info(&mut self) -> calcite_modkit::host::ServerInfo {
        let properties = &self.game.shared.properties;
        let names = ["survival", "creative", "adventure", "spectator"];
        let difficulties = ["peaceful", "easy", "normal", "hard"];
        calcite_modkit::host::ServerInfo {
            motd: properties.motd.clone(),
            port: properties.server_port,
            max_players: properties.max_players,
            level_name: properties.level_name.clone(),
            hardcore: properties.hardcore,
            online_mode: properties.online_mode,
            enforce_whitelist: properties.enforce_whitelist,
            white_list: properties.white_list,
            game_mode: names.get(usize::from(properties.game_mode)).copied().unwrap_or("survival").to_owned(),
            difficulty: difficulties.get(usize::from(properties.difficulty)).copied().unwrap_or("easy").to_owned(),
            view_distance: properties.view_distance,
            simulation_distance: properties.simulation_distance,
            spawn_protection: properties.spawn_protection,
            allow_flight: properties.allow_flight,
            ..calcite_modkit::host::ServerInfo::default()
        }
    }

    fn permission_level(&mut self, sender: &Sender) -> i32 {
        match sender {
            Sender::Console => 4,
            Sender::Player(player) => i32::from(self.game.shared.players.op_level(*player)),
        }
    }
}

fn report(errors: &[String]) {
    for error in errors {
        log::error(error);
    }
}

impl Game {
    /// Runs `body` with the mods' state and a host over this game, catching panics so a broken mod cannot take the
    /// server down.
    fn with_mods<R>(&mut self, body: impl FnOnce(&mut ModState, &mut GameHost<'_>) -> R) -> Option<R> {
        let mut state = self.converted_mods.state.take()?;
        let result = {
            let mut host = GameHost { game: self };
            catch_unwind(AssertUnwindSafe(|| body(&mut state, &mut host)))
        };
        self.converted_mods.state = Some(state);
        match result {
            Ok(result) => Some(result),
            Err(_) => {
                log::error("A converted mod panicked; the server carries on without that call");
                None
            }
        }
    }

    /// Starts the converted mods: their initializers, setup listeners and commands, then `SERVER_STARTING`.
    pub(super) fn start_converted_mods(&mut self) {
        if !self.converted_mods.present() {
            return;
        }
        let errors = self.with_mods(|state, host| {
            let ids: Vec<&str> = state.mods.iter().map(|def| def.id).filter(|id| !id.starts_with("library:")).collect();
            log::info(&format!("Loading {} converted mod(s): {}", ids.len(), ids.join(", ")));
            events::start(state, host)
        });
        report(&errors.unwrap_or_default());
        self.decide_mod_conditions();
        self.fire_mods(&GameEvent::ServerStarting);
    }

    /// Runs the resource conditions the mods' data names whose types the mods registered themselves (Farmer's
    /// Delight's config switches, say) through the mods' code. The data loaded before the mods started, taking them
    /// as holding; if one does not, it loads again.
    fn decide_mod_conditions(&mut self) {
        let mut wanted = Vec::new();
        for pack in mod_data_packs() {
            for file in &pack.files {
                if let Some(conditions) = conditions_of(file.text) {
                    mod_conditions(&conditions, &mut wanted);
                }
            }
        }
        let mut decided = Vec::new();
        for condition in wanted {
            let id = condition.get("condition").and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
            let json = condition.to_string();
            let holds = match self.with_mods(|state, host| calcite_modkit::conditions::test(state, host, &id, &json)).flatten() {
                Some(Ok(holds)) => holds,
                Some(Err(error)) => {
                    log::error(&format!("Failed to test resource condition {id}, keeping the files that name it: {error}"));
                    true
                }
                // No mod registered the type: Fabric cannot read it either, and keeps the file.
                None => true,
            };
            decided.push((json, holds));
        }
        let changed = decided.iter().any(|(_, holds)| !holds);
        if let Ok(mut known) = MOD_CONDITIONS.write() {
            *known = decided;
        }
        if changed {
            let selected = self.packs.repository.selected_ids().to_vec();
            if !self.reload_resources(selected) {
                log::error("Failed to reload data after the mods' resource conditions were decided");
            }
        }
    }

    /// Fires a game event at the converted mods and says whether a listener cancelled it.
    pub(super) fn fire_mods(&mut self, event: &GameEvent) -> bool {
        if !self.converted_mods.present() {
            return false;
        }
        let fired = self.with_mods(|state, host| events::fire(state, host, event));
        match fired {
            Some(fired) => {
                report(&fired.errors);
                fired.cancelled
            }
            None => false,
        }
    }

    pub(super) fn mods_listen_to_breaking(&self) -> bool {
        self.converted_mods.listens("fabric:PlayerBlockBreakEvents.BEFORE") || self.converted_mods.listens("neoforge:break")
    }

    /// Runs a command a converted mod registered. Returns false when no mod owns its first word.
    pub(super) fn run_mod_command(&mut self, source: &CommandSource, command: &str) -> bool {
        let Some(state) = &self.converted_mods.state else {
            return false;
        };
        let first = command.trim_start_matches('/').split(' ').next().unwrap_or_default();
        if !state.commands.iter().any(|(_, node)| node.name == first) {
            return false;
        }
        let sender = match source.origin {
            Origin::Player(id) => match &self.peers.get(&id).map(|peer| &peer.listener) {
                Some(Listener::Play(player)) => Sender::Player(player.uuid()),
                _ => Sender::Console,
            },
            _ => Sender::Console,
        };
        self.with_mods(|state, host| events::run_command(state, host, &sender, command)).flatten().is_some()
    }

    /// A mixin site: runs the injectors converted mods aim at a vanilla method, at one point of it.
    pub(super) fn mixin_site(&mut self, target: (&str, &str, &str), point: Point, this: &Value, args: &mut [Value], returned: Option<&Value>) -> Outcome {
        let wanted = self.converted_mods.state.as_ref().is_some_and(|state| mixin::wanted(state, target.0, target.1, target.2));
        if !wanted {
            return Outcome::default();
        }
        let outcome = self.with_mods(|state, host| mixin::site(state, host, target, point, this, args, returned)).unwrap_or_default();
        mixin::report(&outcome, log::error);
        outcome
    }

    pub(super) fn mixins_present(&self) -> bool {
        self.converted_mods.state.as_ref().is_some_and(|state| state.mods.iter().any(|def| !def.mixins.is_empty()))
    }

    /// The handle a mixin sees as `this` for a player.
    pub(super) fn player_value(&self, id: ConnectionId) -> Value {
        self.player(id).map_or_else(Value::null, |player| calcite_modkit::mc::value(calcite_modkit::mc::Mc::Player(player.uuid())))
    }

    /// Fires `BreakAfter` for the blocks players broke since the last call.
    pub(super) fn fire_broken_blocks(&mut self) {
        if self.shared.broken_by_players.is_empty() {
            return;
        }
        let broken = std::mem::take(&mut self.shared.broken_by_players);
        if !self.converted_mods.present() {
            return;
        }
        for (player, level, position, state) in broken {
            let dimension = self.shared.world.levels[level].name.clone();
            let block = state.block().name().to_owned();
            self.fire_mods(&GameEvent::BreakAfter { player, dimension, position, block });
        }
    }
}

impl Game {
    /// Asks converted mods (their `BEFORE` break listeners and mixins on `ServerPlayerGameMode.destroyBlock`) whether a
    /// player may break a block; when refused, the client gets the block back.
    pub(super) fn refused_by_mods(&mut self, id: ConnectionId, request: &calcite_protocol::play::ActionRequest) -> bool {
        let wants_site = self.mixins_present();
        if !self.mods_listen_to_breaking() && !wants_site {
            return false;
        }
        let Some((player, level)) = self.player(id).map(|player| (player.uuid(), player.level_index())) else {
            return false;
        };
        let position = calcite_protocol::play::unpack_block_position(request.position);
        let state = self.shared.world.block_state(level, position);
        if state == BlockState::AIR {
            return false;
        }
        let dimension = self.shared.world.levels[level].name.clone();
        let this = self.player_value(id);
        let pos = calcite_modkit::mc::value(calcite_modkit::mc::Mc::BlockPos(position));
        let site = self.mixin_site(("net/minecraft/server/level/ServerPlayerGameMode", "destroyBlock", "(Lnet/minecraft/core/BlockPos;)Z"), Point::Head, &this, &mut [pos], None);
        let refused = site.cancelled || self.fire_mods(&GameEvent::BreakBefore { player, dimension, position, block: state.block().name().to_owned() });
        if refused && let Some(super::Peer { listener: Listener::Play(listener), commands, .. }) = self.peers.get_mut(&id) {
            listener.refuse_destroy(commands, &self.shared, position, request.sequence);
        }
        refused
    }
}

impl Game {
    /// Applies abilities a converted mod set and sends them to the player's client.
    /// Runs a change a converted mod makes to an online player.
    pub(super) fn with_player_for_mods(&mut self, id: ConnectionId, change: impl FnOnce(&mut PlayListener)) {
        if let Some(peer) = self.peers.get_mut(&id)
            && let super::Listener::Play(player) = &mut peer.listener
        {
            change(player);
        }
    }

    pub(super) fn set_player_abilities(&mut self, id: ConnectionId, abilities: calcite_modkit::host::Abilities) {
        let Some(peer) = self.peers.get_mut(&id) else {
            return;
        };
        let commands = peer.commands.clone();
        if let super::Listener::Play(player) = &mut peer.listener {
            player.set_abilities_from_mods(abilities, &commands);
        }
    }
}

#[cfg(test)]
mod load_condition_tests {
    use super::{MOD_CONDITIONS, conditions_of, load_conditions_hold, mod_conditions};

    #[test]
    fn fabric_conditions_decide_whether_a_file_loads() {
        assert!(load_conditions_hold(r#"{"type":"minecraft:crafting_shaped"}"#));
        assert!(!load_conditions_hold(r#"{"fabric:load_conditions":[{"condition":"fabric:all_mods_loaded","values":["create"]}]}"#));
        assert!(load_conditions_hold(r#"{"fabric:load_conditions":[{"condition":"fabric:all_mods_loaded","values":["minecraft","fabric-api"]}]}"#));
        assert!(load_conditions_hold(r#"{"fabric:load_conditions":[{"condition":"fabric:not","value":{"condition":"fabric:any_mods_loaded","values":["create"]}}]}"#));
        assert!(!load_conditions_hold(r#"{"fabric:load_conditions":{"condition":"fabric:or","values":[{"condition":"fabric:all_mods_loaded","values":["create"]}]}}"#));
        assert!(load_conditions_hold(r#"{"fabric:load_conditions":[{"condition":"farmersdelight:vanilla_crates_enabled"}]}"#));
    }

    #[test]
    fn mod_conditions_follow_what_the_mods_decided() {
        let file = r#"{"fabric:load_conditions":[{"condition":"fabric:not","value":{"condition":"testmod:switch","on":false}}]}"#;
        let mut wanted = Vec::new();
        mod_conditions(&conditions_of(file).unwrap(), &mut wanted);
        assert_eq!(wanted, vec![serde_json::json!({"condition":"testmod:switch","on":false})]);
        assert!(!load_conditions_hold(file));
        *MOD_CONDITIONS.write().unwrap() = vec![(wanted[0].to_string(), false)];
        assert!(load_conditions_hold(file));
        MOD_CONDITIONS.write().unwrap().clear();
    }
}
