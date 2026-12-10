//! Calling converted mods from the server: starting them, firing game events at their listeners and running their commands.

use crate::class::JResult;
use crate::host::{Host, Sender, Text};
use crate::mc::{self, Arg, ArgKind, CommandNode, GameEventData, Mc, Requirement};
use crate::rt::{Handler, ModState, Rt, Thrown};
use crate::value::{Obj, Value};

/// Something that happened in the game that mods may listen for.
#[derive(Clone, Debug)]
pub enum GameEvent {
    ServerStarting,
    ServerStarted,
    ServerStopping,
    ServerStopped,
    TickStart,
    TickEnd,
    Join(u128),
    Leave(u128),
    /// Before a chat message goes out: listeners may cancel it.
    ChatAllow { player: u128, text: String },
    /// After a chat message went out.
    Chat { player: u128, text: String },
    /// Before a player breaks a block: listeners may cancel it.
    BreakBefore { player: u128, dimension: String, position: [i32; 3], block: String },
    BreakAfter { player: u128, dimension: String, position: [i32; 3], block: String },
    Death { player: u128, cause: String },
    RegisterCommands,
}

#[derive(Default, Debug)]
pub struct Fired {
    pub cancelled: bool,
    pub errors: Vec<String>,
}

/// The Fabric events a game event fires, with the callback method and descriptor each listener implements.
fn fabric_keys(event: &GameEvent) -> &'static [(&'static str, &'static str, &'static str)] {
    match event {
        GameEvent::ServerStarting => &[("fabric:ServerLifecycleEvents.SERVER_STARTING", "onServerStarting", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::ServerStarted => &[("fabric:ServerLifecycleEvents.SERVER_STARTED", "onServerStarted", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::ServerStopping => &[("fabric:ServerLifecycleEvents.SERVER_STOPPING", "onServerStopping", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::ServerStopped => &[("fabric:ServerLifecycleEvents.SERVER_STOPPED", "onServerStopped", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::TickStart => &[("fabric:ServerTickEvents.START_SERVER_TICK", "onStartTick", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::TickEnd => &[("fabric:ServerTickEvents.END_SERVER_TICK", "onEndTick", "(Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::Join(_) => &[
            ("fabric:ServerPlayConnectionEvents.INIT", "onPlayInit", "(Lnet/minecraft/server/network/ServerGamePacketListenerImpl;Lnet/minecraft/server/MinecraftServer;)V"),
            ("fabric:ServerPlayConnectionEvents.JOIN", "onPlayReady", "(Lnet/minecraft/server/network/ServerGamePacketListenerImpl;Lnet/fabricmc/fabric/api/networking/v1/PacketSender;Lnet/minecraft/server/MinecraftServer;)V"),
            ("fabric:ServerEntityEvents.ENTITY_LOAD", "onLoad", "(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/server/level/ServerLevel;)V"),
        ],
        GameEvent::Leave(_) => &[("fabric:ServerPlayConnectionEvents.DISCONNECT", "onPlayDisconnect", "(Lnet/minecraft/server/network/ServerGamePacketListenerImpl;Lnet/minecraft/server/MinecraftServer;)V")],
        GameEvent::ChatAllow { .. } => &[("fabric:ServerMessageEvents.ALLOW_CHAT_MESSAGE", "allowChatMessage", "(Lnet/minecraft/network/chat/PlayerChatMessage;Lnet/minecraft/server/level/ServerPlayer;Lnet/minecraft/network/chat/ChatType$Bound;)Z")],
        GameEvent::Chat { .. } => &[("fabric:ServerMessageEvents.CHAT_MESSAGE", "onChatMessage", "(Lnet/minecraft/network/chat/PlayerChatMessage;Lnet/minecraft/server/level/ServerPlayer;Lnet/minecraft/network/chat/ChatType$Bound;)V")],
        GameEvent::BreakBefore { .. } => &[("fabric:PlayerBlockBreakEvents.BEFORE", "beforeBlockBreak", "(Lnet/minecraft/world/level/Level;Lnet/minecraft/world/entity/player/Player;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/level/block/state/BlockState;Lnet/minecraft/world/level/block/entity/BlockEntity;)Z")],
        GameEvent::BreakAfter { .. } => &[("fabric:PlayerBlockBreakEvents.AFTER", "afterBlockBreak", "(Lnet/minecraft/world/level/Level;Lnet/minecraft/world/entity/player/Player;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/level/block/state/BlockState;Lnet/minecraft/world/level/block/entity/BlockEntity;)V")],
        GameEvent::Death { .. } => &[("fabric:ServerLivingEntityEvents.AFTER_DEATH", "afterDeath", "(Lnet/minecraft/world/entity/LivingEntity;Lnet/minecraft/world/damagesource/DamageSource;)V")],
        GameEvent::RegisterCommands => &[("fabric:CommandRegistrationCallback.EVENT", "register", "(Lcom/mojang/brigadier/CommandDispatcher;Lnet/minecraft/commands/CommandBuildContext;Lnet/minecraft/commands/Commands$CommandSelection;)V")],
    }
}

fn neoforge_key(event: &GameEvent) -> &'static str {
    match event {
        GameEvent::ServerStarting => "neoforge:starting",
        GameEvent::ServerStarted => "neoforge:started",
        GameEvent::ServerStopping => "neoforge:stopping",
        GameEvent::ServerStopped => "neoforge:stopped",
        GameEvent::TickStart => "neoforge:tick_start",
        GameEvent::TickEnd => "neoforge:tick_end",
        GameEvent::Join(_) => "neoforge:join",
        GameEvent::Leave(_) => "neoforge:leave",
        GameEvent::ChatAllow { .. } => "neoforge:chat",
        GameEvent::BreakBefore { .. } => "neoforge:break",
        GameEvent::Death { .. } => "neoforge:death",
        GameEvent::RegisterCommands => "neoforge:commands",
        GameEvent::Chat { .. } | GameEvent::BreakAfter { .. } => "",
    }
}

/// Every Fabric and NeoForge event Calcite fires, for the converter's coverage report.
pub fn fired_keys() -> Vec<&'static str> {
    let all = [
        GameEvent::ServerStarting,
        GameEvent::ServerStarted,
        GameEvent::ServerStopping,
        GameEvent::ServerStopped,
        GameEvent::TickStart,
        GameEvent::TickEnd,
        GameEvent::Join(0),
        GameEvent::Leave(0),
        GameEvent::ChatAllow { player: 0, text: String::new() },
        GameEvent::Chat { player: 0, text: String::new() },
        GameEvent::BreakBefore { player: 0, dimension: String::new(), position: [0; 3], block: String::new() },
        GameEvent::BreakAfter { player: 0, dimension: String::new(), position: [0; 3], block: String::new() },
        GameEvent::Death { player: 0, cause: String::new() },
        GameEvent::RegisterCommands,
    ];
    let mut keys: Vec<&'static str> = all.iter().flat_map(|event| fabric_keys(event).iter().map(|(key, _, _)| *key).chain(Some(neoforge_key(event)))).filter(|key| !key.is_empty()).collect();
    keys.push("neoforge:setup");
    keys
}

fn fabric_arguments(event: &GameEvent, key: &str) -> Vec<Value> {
    let server = mc::value(Mc::Server);
    match event {
        GameEvent::Join(player) if key.ends_with("INIT") => vec![mc::value(Mc::PacketListener(*player)), server],
        GameEvent::Join(player) if key.ends_with("ENTITY_LOAD") => vec![mc::value(Mc::Player(*player)), mc::value(Mc::Level("minecraft:overworld".to_owned()))],
        GameEvent::Join(player) => vec![mc::value(Mc::PacketListener(*player)), mc::value(Mc::PacketSender), server],
        GameEvent::Leave(player) => vec![mc::value(Mc::PacketListener(*player)), server],
        GameEvent::ChatAllow { player, text } | GameEvent::Chat { player, text } => {
            vec![mc::value(Mc::ChatMessage(text.clone())), mc::value(Mc::Player(*player)), mc::value(Mc::MinecraftValue("ChatType$Bound"))]
        }
        GameEvent::BreakBefore { player, dimension, position, block } | GameEvent::BreakAfter { player, dimension, position, block } => vec![
            mc::value(Mc::Level(dimension.clone())),
            mc::value(Mc::Player(*player)),
            mc::value(Mc::BlockPos(*position)),
            mc::value(Mc::BlockState(block.clone())),
            Value::null(),
        ],
        GameEvent::Death { player, cause } => vec![mc::value(Mc::Player(*player)), mc::value(Mc::DamageSource(cause.clone()))],
        GameEvent::RegisterCommands => vec![mc::value(Mc::Dispatcher), mc::value(Mc::MinecraftValue("CommandBuildContext")), mc::value(Mc::MinecraftValue("Commands$CommandSelection.DEDICATED"))],
        _ => vec![server],
    }
}

fn neoforge_object(event: &GameEvent, key: &str) -> Obj {
    let mut data = GameEventData { key: key.to_owned(), ..GameEventData::default() };
    match event {
        GameEvent::Join(player) | GameEvent::Leave(player) => data.player = Some(*player),
        GameEvent::ChatAllow { player, text } => {
            data.player = Some(*player);
            data.text = Some(text.clone());
        }
        GameEvent::BreakBefore { player, dimension, position, block } => {
            data.player = Some(*player);
            data.dimension = Some(dimension.clone());
            data.position = Some(*position);
            data.block = Some(block.clone());
        }
        GameEvent::Death { player, cause } => {
            data.player = Some(*player);
            data.text = Some(cause.clone());
        }
        _ => {}
    }
    Obj::mc(Mc::GameEvent(data))
}

/// Calls every listener of an event, in registration order, the way Fabric's and NeoForge's buses do.
pub fn fire(state: &mut ModState, host: &mut dyn Host, event: &GameEvent) -> Fired {
    let mut fired = Fired::default();
    if matches!(event, GameEvent::TickStart) {
        fired.errors.extend(crate::executor::run_due(state, host));
    }
    if let GameEvent::Join(player) = event {
        fired.errors.extend(crate::mixin::construct_player(state, host, *player));
    }
    for (key, method, descriptor) in fabric_keys(event) {
        let count = state.listeners.get(*key).map_or(0, Vec::len);
        for index in 0..count {
            let (mod_index, callback) = match state.listeners.get(*key).and_then(|listeners| listeners.get(index)) {
                Some(listener) => match &listener.handler {
                    Handler::Callback(obj) => (listener.mod_index, obj.clone()),
                    Handler::Method { .. } => continue,
                },
                None => continue,
            };
            state.current = mod_index;
            let mut rt = Rt::new(state, host);
            match rt.call_functional(&callback, method, descriptor, &fabric_arguments(event, key)) {
                // An `ALLOW_` or `BEFORE` listener returning false stops the action.
                Ok(result) if descriptor.ends_with(")Z") && !result.z() => {
                    fired.cancelled = true;
                    break;
                }
                Ok(_) => {}
                Err(thrown) => fired.errors.push(failure(&mut rt, mod_index, key, &thrown)),
            }
        }
    }
    let key = neoforge_key(event);
    if !key.is_empty() {
        fire_neoforge(state, host, key, event, &mut fired);
    }
    fired
}

fn fire_neoforge(state: &mut ModState, host: &mut dyn Host, key: &str, event: &GameEvent, fired: &mut Fired) {
    let count = state.listeners.get(key).map_or(0, Vec::len);
    if count == 0 {
        return;
    }
    let object = neoforge_object(event, key);
    for index in 0..count {
        let Some(listener) = state.listeners.get(key).and_then(|listeners| listeners.get(index)) else {
            continue;
        };
        let mod_index = listener.mod_index;
        let handler = match &listener.handler {
            Handler::Callback(obj) => Err(obj.clone()),
            Handler::Method { code, receiver } => Ok((*code, receiver.clone())),
        };
        state.current = mod_index;
        let mut rt = Rt::new(state, host);
        let result = match handler {
            Err(callback) => rt.call_functional(&callback, "accept", "(Ljava/lang/Object;)V", &[Value::of(object.clone())]),
            Ok((code, receiver)) => {
                let mut args: Vec<Value> = receiver.map(Value::of).into_iter().collect();
                args.push(Value::of(object.clone()));
                rt.enter(code, &args)
            }
        };
        if let Err(thrown) = result {
            fired.errors.push(failure(&mut rt, mod_index, key, &thrown));
        }
    }
    if let Some(Mc::GameEvent(data)) = object.as_mc() {
        fired.cancelled |= data.cancelled;
    }
}

fn failure(rt: &mut Rt<'_>, mod_index: usize, key: &str, thrown: &Thrown) -> String {
    let name = rt.state.mods.get(mod_index).map_or("?", |def| def.id);
    format!("{name} failed handling {key}: {}", rt.describe(thrown))
}

/// Starts every converted mod, runs their setup listeners and collects their commands. Returns the errors.
pub fn start(state: &mut ModState, host: &mut dyn Host) -> Vec<String> {
    let mut errors = Vec::new();
    {
        let mut rt = Rt::new(state, host);
        rt.start_mods(|def, error| errors.push(format!("{} failed to start: {error}", def.id)));
    }
    let mut fired = Fired::default();
    fire_neoforge(state, host, "neoforge:setup", &GameEvent::ServerStarting, &mut fired);
    errors.extend(fired.errors);
    errors.extend(fire(state, host, &GameEvent::RegisterCommands).errors);
    errors.extend(crate::reload::run_listeners(state, host));
    errors
}

// ---- commands ----

/// The names of the commands converted mods registered.
pub fn command_names(state: &ModState) -> Vec<String> {
    state.commands.iter().map(|(_, node)| node.name.clone()).collect()
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn skip_spaces(&mut self) {
        while self.text[self.at..].starts_with(' ') {
            self.at += 1;
        }
    }

    fn done(&self) -> bool {
        self.at >= self.text.len()
    }

    fn word(&mut self) -> Option<String> {
        self.skip_spaces();
        if self.done() {
            return None;
        }
        let rest = &self.text[self.at..];
        let end = rest.find(' ').unwrap_or(rest.len());
        self.at += end;
        Some(rest[..end].to_owned())
    }

    fn quoted(&mut self) -> Option<String> {
        self.skip_spaces();
        let rest = &self.text[self.at..];
        let Some(inner) = rest.strip_prefix('"') else {
            return self.word();
        };
        let end = inner.find('"')?;
        self.at += end + 2;
        Some(inner[..end].to_owned())
    }

    fn rest(&mut self) -> Option<String> {
        self.skip_spaces();
        if self.done() {
            return None;
        }
        let rest = self.text[self.at..].to_owned();
        self.at = self.text.len();
        Some(rest)
    }
}

fn permitted(rt: &mut Rt<'_>, node: &CommandNode, sender: &Sender) -> JResult<bool> {
    let allowed = requirement_met(rt, node, sender);
    if rt.state.trace.is_some() && !matches!(allowed, Ok(true)) {
        eprintln!("[trace] command node '{}' is not allowed for {sender:?}: {:?}", node.name, allowed.as_ref().map_err(|thrown| rt.describe(thrown)));
    }
    allowed
}

fn requirement_met(rt: &mut Rt<'_>, node: &CommandNode, sender: &Sender) -> JResult<bool> {
    match &node.requires {
        None => Ok(true),
        Some(Requirement::Level(level)) => Ok(rt.host.permission_level(sender) >= *level),
        Some(Requirement::Predicate(predicate)) => {
            let source = mc::value(Mc::Source(sender.clone()));
            Ok(rt.call_functional(predicate, "test", "(Ljava/lang/Object;)Z", &[source])?.z())
        }
    }
}

fn parse_argument(rt: &mut Rt<'_>, kind: &ArgKind, reader: &mut Reader<'_>, sender: &Sender) -> Option<Arg> {
    let start = reader.at;
    let parsed = match kind {
        ArgKind::Word => reader.word().map(Arg::Str),
        ArgKind::Quoted => reader.quoted().map(Arg::Str),
        ArgKind::Greedy | ArgKind::Message => reader.rest().map(Arg::Str),
        ArgKind::Int { min, max } => reader.word().and_then(|word| word.parse::<i32>().ok()).filter(|value| value >= min && value <= max).map(Arg::Int),
        ArgKind::Long => reader.word().and_then(|word| word.parse().ok()).map(Arg::Long),
        ArgKind::Double { min, max } => reader.word().and_then(|word| word.parse::<f64>().ok()).filter(|value| value >= min && value <= max).map(Arg::Double),
        ArgKind::Float => reader.word().and_then(|word| word.parse().ok()).map(Arg::Double),
        ArgKind::Bool => reader.word().and_then(|word| match word.as_str() {
            "true" => Some(Arg::Bool(true)),
            "false" => Some(Arg::Bool(false)),
            _ => None,
        }),
        ArgKind::Player | ArgKind::Entity => reader.word().and_then(|word| resolve_players(rt, &word, sender).into_iter().next()).map(Arg::Player),
        ArgKind::Players => reader.word().map(|word| Arg::Players(resolve_players(rt, &word, sender))),
        ArgKind::BlockPos | ArgKind::Vec3 => {
            let origin = match sender {
                Sender::Player(id) => rt.host.player_position(*id).map_or([0.0; 3], |(position, _)| position),
                Sender::Console => [0.0; 3],
            };
            let mut axes = [0.0; 3];
            for (axis, value) in axes.iter_mut().enumerate() {
                let word = reader.word()?;
                *value = match word.strip_prefix('~') {
                    Some("") => origin[axis],
                    Some(offset) => origin[axis] + offset.parse::<f64>().ok()?,
                    None => word.parse().ok()?,
                };
            }
            Some(if matches!(kind, ArgKind::BlockPos) { Arg::Pos(axes.map(|axis| axis.floor() as i32)) } else { Arg::Vec3(axes) })
        }
        ArgKind::Item | ArgKind::Block | ArgKind::Identifier | ArgKind::Dimension | ArgKind::Other(_) => {
            reader.word().map(|word| Arg::Id(if word.contains(':') { word } else { format!("minecraft:{word}") }))
        }
    };
    if parsed.is_none() {
        reader.at = start;
    }
    parsed
}

fn resolve_players(rt: &mut Rt<'_>, selector: &str, sender: &Sender) -> Vec<u128> {
    match selector {
        "@s" | "@p" => match sender {
            Sender::Player(id) => vec![*id],
            Sender::Console => Vec::new(),
        },
        "@a" | "@e" => rt.host.players(),
        "@r" => rt.host.players().into_iter().take(1).collect(),
        name => rt.host.player_by_name(name).into_iter().collect(),
    }
}

enum Walk {
    Run(Obj, Vec<(String, Arg)>),
    Incomplete,
    Denied,
    BadArgument(String),
}

/// The nodes a command line matched, with where each starts and ends in the line (`CommandContext.getNodes`).
type Path = Vec<(String, usize, usize)>;

fn walk(rt: &mut Rt<'_>, node: &CommandNode, reader: &mut Reader<'_>, sender: &Sender, args: &mut Vec<(String, Arg)>, path: &mut Path) -> JResult<Walk> {
    if !permitted(rt, node, sender)? {
        return Ok(Walk::Denied);
    }
    reader.skip_spaces();
    if reader.done() {
        return Ok(match &node.executes {
            Some(command) => Walk::Run(command.clone(), args.clone()),
            None => Walk::Incomplete,
        });
    }
    let mut last_error = None;
    for child in &node.children {
        let start = reader.at;
        match &child.argument {
            None => {
                let Some(word) = reader.word() else {
                    continue;
                };
                if word != child.name {
                    reader.at = start;
                    continue;
                }
            }
            Some(kind) => match parse_argument(rt, kind, reader, sender) {
                Some(value) => args.push((child.name.clone(), value)),
                None => {
                    last_error = Some(format!("Invalid value for {}", child.name));
                    continue;
                }
            },
        }
        path.push((child.name.clone(), start, reader.at));
        match walk(rt, child, reader, sender, args, path)? {
            Walk::Incomplete | Walk::BadArgument(_) | Walk::Denied => {
                reader.at = start;
                path.pop();
                if child.argument.is_some() {
                    args.pop();
                }
            }
            found => return Ok(found),
        }
    }
    Ok(match last_error {
        Some(error) => Walk::BadArgument(error),
        None => Walk::Incomplete,
    })
}

/// Runs a command line if a converted mod registered its first word. `None` means no mod owns the command.
pub fn run_command(state: &mut ModState, host: &mut dyn Host, sender: &Sender, line: &str) -> Option<i32> {
    let line = line.trim_start_matches('/');
    let root_name = line.split(' ').next().unwrap_or_default();
    let (mod_index, root) = state.commands.iter().find(|(_, node)| node.name == root_name).map(|(index, node)| (*index, node.clone()))?;
    state.current = mod_index;
    let mut rt = Rt::new(state, host);
    let mut reader = Reader { text: line, at: root_name.len() };
    let mut args = Vec::new();
    let mut path = vec![(root_name.to_owned(), 0, root_name.len())];
    let walked = match walk(&mut rt, &root, &mut reader, sender, &mut args, &mut path) {
        Ok(walked) => walked,
        Err(thrown) => {
            let text = rt.describe(&thrown);
            rt.host.reply(sender, &Text::literal(text), true);
            return Some(0);
        }
    };
    match walked {
        Walk::Run(command, args) => {
            let context = mc::value(Mc::Context { sender: sender.clone(), args, input: line.to_owned(), nodes: path });
            match rt.call_functional(&command, "run", "(Lcom/mojang/brigadier/context/CommandContext;)I", &[context]) {
                Ok(result) => Some(result.i()),
                Err(thrown) => {
                    let message = rt.message_of(&thrown.0).unwrap_or_else(|| rt.describe(&thrown));
                    rt.host.reply(sender, &Text::literal(message), true);
                    Some(0)
                }
            }
        }
        Walk::Denied | Walk::Incomplete => {
            rt.host.reply(sender, &Text::literal("Unknown or incomplete command, see below for error"), true);
            Some(0)
        }
        Walk::BadArgument(error) => {
            rt.host.reply(sender, &Text::literal(error), true);
            Some(0)
        }
    }
}
