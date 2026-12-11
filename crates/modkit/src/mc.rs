//! The bridge: Minecraft, Fabric API, NeoForge, Forge, Brigadier and logging calls, answered by Calcite through [`Host`].
//!
//! Calls are matched by the class family of their owner (a call through `ServerPlayer`, `Player` or `Entity` reaches the
//! same Rust code), then by name and descriptor. [`lookup`] is also how calcite-modport measures coverage, so a call it
//! reports as bridged is a call that runs.

use std::fmt;

use crate::class::JResult;
use crate::host::{Content, LogLevel, Sender, Text};
use crate::jdk::{self, Native, arg_str, boolean, string};
use crate::rt::{Call, Handler, Rt};
use crate::value::{Array, Kind, Obj, Ref, Value};

#[derive(Clone)]
pub enum Mc {
    Server,
    PlayerList,
    Commands,
    Player(u128),
    Inventory(u128),
    GameProfile(u128),
    PacketListener(u128),
    PacketSender,
    Level(String),
    /// A resource key: its identifier, then its registry's (empty where it is not known).
    ResourceKey(String, String),
    Component(Text),
    Formatting(String),
    ItemStack { item: String, count: i32 },
    Item(String),
    Block(String),
    BlockState(String),
    BlockPos([i32; 3]),
    Vec3([f64; 3]),
    Identifier(String),
    Logger(String),
    Event(String),
    EventBus { game: bool },
    ModContainer(&'static str),
    Dist,
    LoadingContext,
    ChatMessage(String),
    Dispatcher,
    Builder(CommandNode),
    CommandNodeHandle(String),
    ArgumentType(ArgKind),
    Context { sender: Sender, args: Vec<(String, Arg)>, input: String, nodes: Vec<(String, usize, usize)> },
    /// A node of a parsed command line: its name and where it starts and ends in the line.
    ParsedNode(String, usize, usize),
    /// A `StringRange`: start and end.
    Range(usize, usize),
    Source(Sender),
    Permission(i32),
    InteractionHand(bool),
    InteractionResult(String),
    GameEvent(GameEventData),
    Callback { cancellable: bool, cancelled: bool, value: Option<Box<Value>> },
    /// A value captured for `@WrapOperation`: calling it runs the original operation.
    Operation { owner: &'static str, name: &'static str, descriptor: &'static str, call: Call },
    BlockEntity,
    ModMetadata(&'static str),
    Version(String),
    DamageSource(String),
    Style(crate::host::Style),
    TextColor(String),
    ClickEvent(crate::host::ClickEvent),
    HoverEvent(Box<Text>),
    Contents(Content),
    /// A player's abilities.
    Abilities(u128),
    /// A tab list packet a mod built.
    InfoPacket(crate::host::PlayerInfoPacket),
    /// A boss bar packet a mod built.
    BossPacket(crate::host::BossPacket),
    /// A player's `FoodData`.
    Food(u128),
    /// A player's `ServerPlayerGameMode`.
    PlayerGameMode(u128),
    /// A dimension's type, by the dimension's name.
    DimensionType(String),
    /// A world clock (`Holder<WorldClock>`), by its name.
    Clock(String),
    /// A dimension's world border.
    WorldBorder(String),
    /// A `SavedDataType`: its id and the constructor of a fresh instance.
    SavedDataType(String, Option<Obj>),
    /// A Fabric attachment type: its id and the initializer of a default value.
    Attachment(String, Option<Obj>),
    /// An SLF4J marker.
    Marker(String),
    /// Fabric's resource loader, the resource manager mods read data through, and one data file in a mod's jar.
    ResourceLoader,
    ResourceManager,
    Resource(usize, &'static str),
    /// What a reload listener's `reload` is given.
    ReloadState,
    ReloadBarrier,
    /// A codec Calcite implements itself (`ComponentSerialization.CODEC`), or a game codec it has no model of.
    Codec(&'static str),
    MinecraftValue(&'static str),
    /// A data-driven registry the converted game does not load, as the stand-in provider (`STAND_IN_REGISTRIES`)
    /// answers it: every entry a stand-alone holder, every tag empty. Used to bind items' default components.
    StandInRegistry(String),
}

impl fmt::Debug for Mc {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text())
    }
}

impl PartialEq for Mc {
    fn eq(&self, other: &Mc) -> bool {
        match (self, other) {
            (Mc::Player(left), Mc::Player(right)) | (Mc::Inventory(left), Mc::Inventory(right)) | (Mc::GameProfile(left), Mc::GameProfile(right)) => left == right,
            // Keys of different registries differ, as in Java; one whose registry was lost matches on its identifier.
            (Mc::ResourceKey(left, left_registry), Mc::ResourceKey(right, right_registry)) => left == right && (left_registry == right_registry || left_registry.is_empty() || right_registry.is_empty()),
            (Mc::Level(left), Mc::Level(right))
            | (Mc::Item(left), Mc::Item(right))
            | (Mc::Block(left), Mc::Block(right))
            | (Mc::BlockState(left), Mc::BlockState(right))
            | (Mc::Identifier(left), Mc::Identifier(right))
            | (Mc::Formatting(left), Mc::Formatting(right))
            | (Mc::InteractionResult(left), Mc::InteractionResult(right))
            | (Mc::Event(left), Mc::Event(right)) => left == right,
            (Mc::BlockPos(left), Mc::BlockPos(right)) => left == right,
            (Mc::Vec3(left), Mc::Vec3(right)) => left == right,
            (Mc::Component(left), Mc::Component(right)) => left == right,
            (Mc::Style(left), Mc::Style(right)) => left == right,
            (Mc::TextColor(left), Mc::TextColor(right)) => left == right,
            (Mc::ClickEvent(left), Mc::ClickEvent(right)) => left == right,
            (Mc::HoverEvent(left), Mc::HoverEvent(right)) => left == right,
            (Mc::Contents(left), Mc::Contents(right)) => left == right,
            (Mc::ItemStack { item, count }, Mc::ItemStack { item: other_item, count: other_count }) => item == other_item && count == other_count,
            (Mc::Server, Mc::Server) | (Mc::PlayerList, Mc::PlayerList) | (Mc::Commands, Mc::Commands) | (Mc::Dispatcher, Mc::Dispatcher) => true,
            (Mc::InteractionHand(left), Mc::InteractionHand(right)) => left == right,
            (Mc::Permission(left), Mc::Permission(right)) => left == right,
            (Mc::MinecraftValue(left), Mc::MinecraftValue(right)) => left == right,
            _ => false,
        }
    }
}

/// What a game event carries, for NeoForge and Forge event objects.
#[derive(Clone, Debug, Default)]
pub struct GameEventData {
    pub key: String,
    pub player: Option<u128>,
    pub text: Option<String>,
    pub dimension: Option<String>,
    pub position: Option<[i32; 3]>,
    pub block: Option<String>,
    pub cancelled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArgKind {
    Word,
    Quoted,
    Greedy,
    Int { min: i32, max: i32 },
    Long,
    Double { min: f64, max: f64 },
    Float,
    Bool,
    Player,
    Players,
    Entity,
    BlockPos,
    Vec3,
    Item,
    Block,
    Message,
    Identifier,
    Dimension,
    Other(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Str(String),
    Int(i32),
    Long(i64),
    Double(f64),
    Bool(bool),
    Player(u128),
    Players(Vec<u128>),
    Pos([i32; 3]),
    Vec3([f64; 3]),
    Id(String),
}

/// A command a mod registered through Brigadier.
#[derive(Clone)]
pub struct CommandNode {
    pub name: String,
    pub argument: Option<ArgKind>,
    pub executes: Option<Obj>,
    pub requires: Option<Requirement>,
    pub children: Vec<CommandNode>,
    pub redirect: Option<String>,
}

#[derive(Clone)]
pub enum Requirement {
    Level(i32),
    Predicate(Obj),
}

impl CommandNode {
    pub fn literal(name: &str) -> CommandNode {
        CommandNode { name: name.to_owned(), argument: None, executes: None, requires: None, children: Vec::new(), redirect: None }
    }

    /// Adds a child, merging with a literal of the same name the way Brigadier's `then` does.
    pub fn add_child(&mut self, child: CommandNode) {
        if let Some(existing) = self.children.iter_mut().find(|node| node.name == child.name && node.argument == child.argument) {
            if child.executes.is_some() {
                existing.executes = child.executes;
            }
            for grandchild in child.children {
                existing.add_child(grandchild);
            }
            return;
        }
        self.children.push(child);
    }
}

impl Mc {
    /// The Java class this handle stands for, as `getClass` reports it.
    pub fn class(&self) -> &'static str {
        match self {
            Mc::Server => "net/minecraft/server/dedicated/DedicatedServer",
            Mc::PlayerList => "net/minecraft/server/players/PlayerList",
            Mc::Commands => "net/minecraft/commands/Commands",
            Mc::Player(_) => "net/minecraft/server/level/ServerPlayer",
            Mc::Inventory(_) => "net/minecraft/world/entity/player/Inventory",
            Mc::GameProfile(_) => "com/mojang/authlib/GameProfile",
            Mc::PacketListener(_) => "net/minecraft/server/network/ServerGamePacketListenerImpl",
            Mc::PacketSender => "net/fabricmc/fabric/api/networking/v1/PacketSender",
            Mc::Level(_) => "net/minecraft/server/level/ServerLevel",
            Mc::ResourceKey(..) => "net/minecraft/resources/ResourceKey",
            Mc::Component(_) => "net/minecraft/network/chat/MutableComponent",
            Mc::Style(_) | Mc::TextColor(_) | Mc::ClickEvent(_) | Mc::HoverEvent(_) | Mc::Contents(_) => crate::text::class_of(self).unwrap_or("java/lang/Object"),
            Mc::Codec(_) => "com/mojang/serialization/Codec",
            Mc::ResourceLoader => "net/fabricmc/fabric/api/resource/v1/ResourceLoader",
            Mc::Marker(_) => "org/slf4j/Marker",
            Mc::SavedDataType(..) => "net/minecraft/world/level/saveddata/SavedDataType",
            Mc::Attachment(..) => "net/fabricmc/fabric/api/attachment/v1/AttachmentType",
            Mc::WorldBorder(_) => "net/minecraft/world/level/border/WorldBorder",
            Mc::Abilities(_) => "net/minecraft/world/entity/player/Abilities",
            Mc::DimensionType(_) => "net/minecraft/world/level/dimension/DimensionType",
            Mc::PlayerGameMode(_) => "net/minecraft/server/level/ServerPlayerGameMode",
            Mc::Food(_) => "net/minecraft/world/food/FoodData",
            Mc::BossPacket(_) => "net/minecraft/network/protocol/game/ClientboundBossEventPacket",
            Mc::InfoPacket(crate::host::PlayerInfoPacket::Add(_)) => "net/minecraft/network/protocol/game/ClientboundPlayerInfoUpdatePacket",
            Mc::InfoPacket(crate::host::PlayerInfoPacket::Remove(_)) => "net/minecraft/network/protocol/game/ClientboundPlayerInfoRemovePacket",
            Mc::Clock(_) => "net/minecraft/core/Holder$Reference",
            Mc::ResourceManager => "net/minecraft/server/packs/resources/ResourceManager",
            Mc::Resource(..) => "net/minecraft/server/packs/resources/Resource",
            Mc::ReloadState => "net/minecraft/server/packs/resources/PreparableReloadListener$SharedState",
            Mc::ReloadBarrier => "net/minecraft/server/packs/resources/PreparableReloadListener$PreparationBarrier",
            Mc::Formatting(_) => "net/minecraft/ChatFormatting",
            Mc::ItemStack { .. } => "net/minecraft/world/item/ItemStack",
            Mc::Item(_) => "net/minecraft/world/item/Item",
            Mc::Block(_) => "net/minecraft/world/level/block/Block",
            Mc::BlockState(_) => "net/minecraft/world/level/block/state/BlockState",
            Mc::BlockPos(_) => "net/minecraft/core/BlockPos",
            Mc::Vec3(_) => "net/minecraft/world/phys/Vec3",
            Mc::Identifier(_) => "net/minecraft/resources/Identifier",
            Mc::Logger(_) => "org/slf4j/Logger",
            Mc::Event(_) => "net/fabricmc/fabric/api/event/Event",
            Mc::EventBus { .. } => "net/neoforged/bus/api/IEventBus",
            Mc::ModContainer(_) => "net/neoforged/fml/ModContainer",
            Mc::Dist => "net/neoforged/api/distmarker/Dist",
            Mc::LoadingContext => "net/minecraftforge/fml/javafmlmod/FMLJavaModLoadingContext",
            Mc::ChatMessage(_) => "net/minecraft/network/chat/PlayerChatMessage",
            Mc::Dispatcher => "com/mojang/brigadier/CommandDispatcher",
            Mc::Builder(node) if node.argument.is_some() => "com/mojang/brigadier/builder/RequiredArgumentBuilder",
            Mc::Builder(_) => "com/mojang/brigadier/builder/LiteralArgumentBuilder",
            Mc::CommandNodeHandle(_) => "com/mojang/brigadier/tree/LiteralCommandNode",
            Mc::ArgumentType(_) => "com/mojang/brigadier/arguments/ArgumentType",
            Mc::Context { .. } => "com/mojang/brigadier/context/CommandContext",
            Mc::ParsedNode(..) => "com/mojang/brigadier/context/ParsedCommandNode",
            Mc::Range(..) => "com/mojang/brigadier/context/StringRange",
            Mc::Source(_) => "net/minecraft/commands/CommandSourceStack",
            Mc::Permission(_) => "net/minecraft/server/permissions/PermissionCheck",
            Mc::InteractionHand(_) => "net/minecraft/world/InteractionHand",
            Mc::InteractionResult(_) => "net/minecraft/world/InteractionResult",
            Mc::GameEvent(_) => "net/neoforged/bus/api/Event",
            Mc::Callback { value: None, .. } => "org/spongepowered/asm/mixin/injection/callback/CallbackInfo",
            Mc::Callback { .. } => "org/spongepowered/asm/mixin/injection/callback/CallbackInfoReturnable",
            Mc::Operation { .. } => "com/llamalad7/mixinextras/injector/wrapoperation/Operation",
            Mc::BlockEntity => "net/minecraft/world/level/block/entity/BlockEntity",
            Mc::DamageSource(_) => "net/minecraft/world/damagesource/DamageSource",
            Mc::MinecraftValue(_) => "java/lang/Object",
            Mc::StandInRegistry(_) => "net/minecraft/core/HolderLookup$RegistryLookup",
            Mc::ModMetadata(_) => "net/fabricmc/loader/api/metadata/ModMetadata",
            Mc::Version(_) => "net/fabricmc/loader/api/Version",
        }
    }

    /// Whether the handle can stand where the given class is expected.
    pub fn is_a(&self, class: &str) -> bool {
        let family = family(class);
        match self {
            Mc::Player(_) => matches!(family, Family::Player | Family::Source),
            Mc::Component(_) => family == Family::Component,
            Mc::Level(_) => family == Family::Level,
            Mc::Server => matches!(family, Family::Server | Family::Source),
            Mc::Item(_) => matches!(family, Family::Item | Family::ItemLike),
            Mc::Block(_) => matches!(family, Family::Block | Family::ItemLike),
            Mc::BlockPos(_) => family == Family::BlockPos,
            Mc::GameEvent(event) => class.ends_with(event.key.rsplit(':').next().unwrap_or_default()) || class.contains("Event"),
            Mc::Callback { value, .. } => class.ends_with(if value.is_some() { "CallbackInfoReturnable" } else { "CallbackInfo" }) || class.ends_with("CallbackInfo"),
            Mc::StandInRegistry(_) => STAND_IN_INTERFACES.contains(&class),
            _ => self.class() == class,
        }
    }

    /// `toString` of the handle.
    pub fn text(&self) -> String {
        match self {
            Mc::Player(id) => format!("ServerPlayer[{}]", jdk::uuid_text(*id)),
            Mc::Component(text) => text.plain(),
            Mc::ItemStack { item, count } => format!("{count} {item}"),
            Mc::Item(id) | Mc::Identifier(id) | Mc::InteractionResult(id) => id.clone(),
            Mc::Formatting(_) | Mc::Style(_) | Mc::TextColor(_) | Mc::ClickEvent(_) | Mc::HoverEvent(_) | Mc::Contents(_) => crate::text::handle_text(self),
            Mc::Block(id) => format!("Block{{{id}}}"),
            Mc::BlockState(id) => format!("Block{{{id}}}"),
            Mc::BlockPos([x, y, z]) => format!("BlockPos{{x={x}, y={y}, z={z}}}"),
            Mc::Vec3([x, y, z]) => format!("({}, {}, {})", calcite_java::double_to_string(*x), calcite_java::double_to_string(*y), calcite_java::double_to_string(*z)),
            Mc::Level(dimension) => format!("ServerLevel[{dimension}]"),
            Mc::ResourceKey(id, registry) => format!("ResourceKey[{} / {id}]", if registry.is_empty() { "minecraft:dimension" } else { registry }),
            Mc::ChatMessage(text) => text.clone(),
            Mc::Logger(name) => format!("Logger[{name}]"),
            Mc::Event(key) => key.clone(),
            Mc::MinecraftValue(name) => (*name).to_owned(),
            other => other.class().rsplit('/').next().unwrap_or_default().to_owned(),
        }
    }

    /// Stable identity for state that mixins attach to a game object.
    pub fn attachment_key(&self) -> String {
        match self {
            Mc::Player(id) | Mc::Inventory(id) => format!("player:{id:032x}"),
            Mc::Level(dimension) => format!("level:{dimension}"),
            Mc::Server => "server".to_owned(),
            Mc::BlockPos([x, y, z]) => format!("pos:{x},{y},{z}"),
            other => other.text(),
        }
    }
}

/// Groups of Minecraft classes that one Rust handle stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Player,
    Inventory,
    Component,
    Server,
    PlayerList,
    Level,
    Item,
    Block,
    ItemLike,
    ItemStack,
    BlockState,
    BlockPos,
    Vec3,
    Identifier,
    Logger,
    Source,
    Commands,
    Brigadier,
    Context,
    ArgumentType,
    FabricEvent,
    EventBus,
    GameEvent,
    Callback,
    Operation,
    ChatMessage,
    PacketListener,
    GameProfile,
    ResourceKey,
    Formatting,
    Other,
}

pub fn family(class: &str) -> Family {
    match class {
        "net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player" | "net/minecraft/world/entity/LivingEntity" | "net/minecraft/world/entity/Entity" => Family::Player,
        "net/minecraft/world/entity/player/Inventory" => Family::Inventory,
        "net/minecraft/network/chat/Component" | "net/minecraft/network/chat/MutableComponent" => Family::Component,
        "net/minecraft/server/MinecraftServer" | "net/minecraft/server/dedicated/DedicatedServer" => Family::Server,
        "net/minecraft/server/players/PlayerList" | "net/minecraft/server/dedicated/DedicatedPlayerList" => Family::PlayerList,
        "net/minecraft/world/level/Level" | "net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/LevelAccessor" | "net/minecraft/world/level/LevelReader" | "net/minecraft/world/level/BlockGetter" | "net/minecraft/world/level/LevelWriter" | "net/minecraft/world/level/ServerLevelAccessor" => Family::Level,
        "net/minecraft/world/item/Item" | "net/minecraft/world/item/BlockItem" => Family::Item,
        "net/minecraft/world/level/block/Block" => Family::Block,
        "net/minecraft/world/level/ItemLike" => Family::ItemLike,
        "net/minecraft/world/item/ItemStack" => Family::ItemStack,
        "net/minecraft/world/level/block/state/BlockState" | "net/minecraft/world/level/block/state/BlockBehaviour$BlockStateBase" => Family::BlockState,
        "net/minecraft/core/BlockPos" | "net/minecraft/core/Vec3i" | "net/minecraft/core/BlockPos$MutableBlockPos" => Family::BlockPos,
        "net/minecraft/world/phys/Vec3" | "net/minecraft/core/Position" => Family::Vec3,
        "net/minecraft/resources/Identifier" | "net/minecraft/resources/ResourceLocation" => Family::Identifier,
        "org/slf4j/Logger" | "org/slf4j/LoggerFactory" | "com/mojang/logging/LogUtils" | "org/apache/logging/log4j/Logger" | "org/apache/logging/log4j/LogManager" | "java/util/logging/Logger" => Family::Logger,
        "net/minecraft/commands/CommandSourceStack" | "net/minecraft/commands/SharedSuggestionProvider" | "net/minecraft/commands/CommandSource" => Family::Source,
        "net/minecraft/commands/Commands" => Family::Commands,
        "com/mojang/brigadier/CommandDispatcher" | "com/mojang/brigadier/builder/LiteralArgumentBuilder" | "com/mojang/brigadier/builder/RequiredArgumentBuilder" | "com/mojang/brigadier/builder/ArgumentBuilder" | "com/mojang/brigadier/tree/CommandNode" | "com/mojang/brigadier/tree/LiteralCommandNode" | "com/mojang/brigadier/tree/RootCommandNode" => Family::Brigadier,
        "com/mojang/brigadier/context/CommandContext" => Family::Context,
        "com/mojang/brigadier/arguments/StringArgumentType" | "com/mojang/brigadier/arguments/IntegerArgumentType" | "com/mojang/brigadier/arguments/DoubleArgumentType" | "com/mojang/brigadier/arguments/BoolArgumentType" | "com/mojang/brigadier/arguments/LongArgumentType" | "com/mojang/brigadier/arguments/FloatArgumentType" | "net/minecraft/commands/arguments/EntityArgument" | "net/minecraft/commands/arguments/coordinates/BlockPosArgument" | "net/minecraft/commands/arguments/MessageArgument" | "net/minecraft/commands/arguments/coordinates/Vec3Argument" | "net/minecraft/commands/arguments/IdentifierArgument" | "net/minecraft/commands/arguments/DimensionArgument" | "net/minecraft/commands/arguments/GameProfileArgument" | "net/minecraft/commands/arguments/GameModeArgument" | "net/minecraft/commands/arguments/TimeArgument" | "net/minecraft/commands/arguments/ComponentArgument" => Family::ArgumentType,
        "net/fabricmc/fabric/api/event/Event" => Family::FabricEvent,
        "net/neoforged/bus/api/IEventBus" | "net/minecraftforge/eventbus/api/IEventBus" | "net/minecraftforge/eventbus/api/bus/BusGroup" => Family::EventBus,
        "org/spongepowered/asm/mixin/injection/callback/CallbackInfo" | "org/spongepowered/asm/mixin/injection/callback/CallbackInfoReturnable" => Family::Callback,
        "com/llamalad7/mixinextras/injector/wrapoperation/Operation" => Family::Operation,
        "net/minecraft/network/chat/PlayerChatMessage" => Family::ChatMessage,
        "net/minecraft/server/network/ServerGamePacketListenerImpl" | "net/minecraft/server/network/ServerCommonPacketListenerImpl" => Family::PacketListener,
        "com/mojang/authlib/GameProfile" | "net/minecraft/server/players/NameAndId" => Family::GameProfile,
        "net/minecraft/resources/ResourceKey" => Family::ResourceKey,
        "net/minecraft/ChatFormatting" => Family::Formatting,
        class if is_game_event(class) => Family::GameEvent,
        _ => Family::Other,
    }
}

fn is_game_event(class: &str) -> bool {
    class.starts_with("net/neoforged/neoforge/event/") || class.starts_with("net/minecraftforge/event/") || class.starts_with("net/neoforged/fml/event/") || class.starts_with("net/minecraftforge/fml/event/") || class == "net/neoforged/bus/api/Event" || class == "net/neoforged/bus/api/ICancellableEvent"
}

/// The class a handle reports for objects of the given game class, so mixin fields line up with handles.
pub fn family_class(class: &'static str) -> &'static str {
    match family(class) {
        Family::Player => "net/minecraft/server/level/ServerPlayer",
        Family::Level => "net/minecraft/server/level/ServerLevel",
        Family::Server => "net/minecraft/server/dedicated/DedicatedServer",
        Family::Component => "net/minecraft/network/chat/MutableComponent",
        _ => class,
    }
}

/// Supertypes of the Minecraft classes handles stand for, for `instanceof` and inherited calls.
pub fn supertypes(class: &str) -> &'static [&'static str] {
    if let Some(found) = crate::text::supertypes(class) {
        return found;
    }
    match class {
        "net/minecraft/server/level/ServerPlayer" => &["net/minecraft/world/entity/player/Player"],
        "net/minecraft/world/entity/player/Player" => &["net/minecraft/world/entity/LivingEntity"],
        "net/minecraft/world/entity/LivingEntity" => &["net/minecraft/world/entity/Entity"],
        "net/minecraft/network/chat/MutableComponent" => &["net/minecraft/network/chat/Component"],
        "net/minecraft/server/level/ServerLevel" => &["net/minecraft/world/level/Level"],
        "net/minecraft/world/level/Level" => &["net/minecraft/world/level/LevelAccessor"],
        "net/minecraft/server/dedicated/DedicatedServer" => &["net/minecraft/server/MinecraftServer"],
        "net/minecraft/world/item/Item" | "net/minecraft/world/level/block/Block" => &["net/minecraft/world/level/ItemLike"],
        "net/minecraft/core/BlockPos" => &["net/minecraft/core/Vec3i"],
        "org/spongepowered/asm/mixin/injection/callback/CallbackInfoReturnable" => &["org/spongepowered/asm/mixin/injection/callback/CallbackInfo"],
        "com/mojang/brigadier/builder/LiteralArgumentBuilder" | "com/mojang/brigadier/builder/RequiredArgumentBuilder" => &["com/mojang/brigadier/builder/ArgumentBuilder"],
        _ => &[],
    }
}

// ---- helpers ----

#[track_caller]
fn handle(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<Mc> {
    match args.get(index).and_then(Value::r).and_then(|obj| obj.as_mc()) {
        Some(found) => Ok(found),
        None => Err(rt.null_pointer()),
    }
}

#[track_caller]
fn this(rt: &Rt<'_>, args: &[Value]) -> JResult<Mc> {
    handle(rt, args, 0)
}

pub(crate) fn this_handle(rt: &Rt<'_>, args: &[Value]) -> JResult<Mc> {
    handle(rt, args, 0)
}

pub(crate) fn handle_at(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<Mc> {
    handle(rt, args, index)
}

pub fn value(handle: Mc) -> Value {
    Value::of(Obj::mc(handle))
}

/// The players of a collection, or a single player.
fn players_in(rt: &mut Rt<'_>, value: &Value) -> JResult<Vec<u128>> {
    if let Some(Mc::Player(id)) = value.r().and_then(|obj| obj.as_mc()) {
        return Ok(vec![id]);
    }
    let mut ids = Vec::new();
    for item in crate::inherit::elements(rt, value)? {
        ids.push(player_id(rt, &item)?);
    }
    Ok(ids)
}

/// The player a value stands for (a player, their connection, a command source).
pub fn player_id(rt: &Rt<'_>, value: &Value) -> JResult<u128> {
    player_of(rt, std::slice::from_ref(value), 0)
}

#[track_caller]
fn player_of(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<u128> {
    match handle(rt, args, index)? {
        Mc::Player(id) | Mc::Inventory(id) | Mc::PacketListener(id) => Ok(id),
        Mc::Source(Sender::Player(id)) => Ok(id),
        other => Err(rt.throwable("java/lang/ClassCastException", Some(format!("{} is not a player", other.text())))),
    }
}

use crate::text::{component, text_of};

#[track_caller]
fn position_of(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<[i32; 3]> {
    match handle(rt, args, index)? {
        Mc::BlockPos(position) => Ok(position),
        Mc::Vec3([x, y, z]) => Ok([x.floor() as i32, y.floor() as i32, z.floor() as i32]),
        other => Err(rt.throwable("java/lang/ClassCastException", Some(format!("{} is not a position", other.text())))),
    }
}

fn block_id(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<String> {
    match handle(rt, args, index)? {
        Mc::Block(id) | Mc::BlockState(id) | Mc::Item(id) => Ok(id),
        Mc::ItemStack { item, .. } => Ok(item),
        other => Err(rt.throwable("java/lang/ClassCastException", Some(format!("{} is not a block or item", other.text())))),
    }
}

/// The provider whose data-driven registries are stand-ins (`Mc::StandInRegistry`), and the interfaces a stand-in
/// registry is.
pub const STAND_IN_REGISTRIES: &str = "StandInRegistries";
const STAND_IN_INTERFACES: [&str; 4] = ["net/minecraft/core/HolderLookup$RegistryLookup", "net/minecraft/core/HolderLookup", "net/minecraft/core/HolderGetter", "net/minecraft/core/HolderOwner"];

/// The registry of dimensions, and the registry of registries (whose keys name the registries).
const DIMENSION: &str = "minecraft:dimension";
const ROOT: &str = "minecraft:root";

/// The identifier of a resource key given as an argument (a registry's key, for `ResourceKey.create`); empty when
/// it is not a key Calcite answers.
fn key_id(key: &Value) -> String {
    match key.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::ResourceKey(id, _)) => id,
        _ => String::new(),
    }
}

fn dimension_of(rt: &mut Rt<'_>, args: &[Value], index: usize) -> JResult<String> {
    match handle(rt, args, index)? {
        Mc::Level(dimension) | Mc::ResourceKey(dimension, _) => Ok(dimension),
        Mc::Player(id) => Ok(rt.host.player_position(id).map_or_else(|| "minecraft:overworld".to_owned(), |(_, dimension)| dimension)),
        _ => Ok("minecraft:overworld".to_owned()),
    }
}

/// Turns a Java constant name such as `DIAMOND_ORE` into a registry id such as `minecraft:diamond_ore`.
pub fn registry_id(field: &str) -> String {
    format!("minecraft:{}", field.to_lowercase())
}

fn sender_of(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<Sender> {
    match handle(rt, args, index)? {
        Mc::Source(sender) => Ok(sender),
        Mc::Player(id) => Ok(Sender::Player(id)),
        _ => Ok(Sender::Console),
    }
}

fn log_formatted(rt: &mut Rt<'_>, logger: &str, level: LogLevel, args: &[Value]) -> JResult<Value> {
    // `info(Marker, message, ...)`: the marker only routes the message, so it is left out.
    if args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()).is_some_and(|handle| matches!(handle, Mc::Marker(_))) {
        let mut rest = vec![args[0].clone()];
        rest.extend_from_slice(&args[2..]);
        return log_formatted(rt, logger, level, &rest);
    }
    let pattern = args.get(1).map(|value| rt.stringify(b'L', value)).transpose()?.unwrap_or_default();
    let mut values: Vec<Value> = Vec::new();
    for value in &args[2.min(args.len())..] {
        match value.r() {
            Some(obj) if matches!(&*obj.borrow(), Kind::Array(_)) => {
                if let Kind::Array(array) = &*obj.borrow() {
                    values.extend(array.values());
                }
            }
            _ => values.push(value.clone()),
        }
    }
    let mut out = String::new();
    let mut rest = pattern.as_str();
    let mut next = values.iter();
    let mut trailing_exception = None;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        match next.next() {
            Some(value) => out.push_str(&rt.stringify(b'L', value)?),
            None => out.push_str("{}"),
        }
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    if let Some(last) = next.last()
        && let Some(obj) = last.r()
        && (matches!(&*obj.borrow(), Kind::Throwable { .. }) || rt.instance_of(&Some(obj.clone()), "java/lang/Throwable"))
    {
        trailing_exception = Some(rt.describe(&crate::rt::Thrown(obj)));
    }
    if let Some(exception) = trailing_exception {
        out.push('\n');
        out.push_str(&exception);
    }
    rt.host.log(level, logger, &out);
    Ok(Value::Void)
}

// ---- statics and fields ----

/// Where the converter leaves the constants it evaluated (`calcite_modport::constants`).
const NATIVE_CONSTANTS: &str = "calcite/native-constants.txt";

/// A constant the converter evaluated.
#[derive(Clone, Debug)]
pub enum NativeConstant {
    Handle(Mc),
    Int(i64),
    Num(f64),
}

/// A static final of a vanilla class the bridge answers whose value is plain data (a number, a vector, an
/// identifier, a resource key), as the converter evaluated its static initializer, given as the field's type.
fn native_constant(rt: &mut Rt<'_>, class: &str, field: &str, descriptor: &str) -> Option<Value> {
    if rt.state.native_constants.is_none() {
        let mut constants = std::collections::HashMap::new();
        for text in rt.state.mods.iter().filter_map(|def| def.resource(NATIVE_CONSTANTS)).filter_map(|bytes| std::str::from_utf8(bytes).ok()) {
            for line in text.lines() {
                let parts: Vec<&'static str> = line.split('\t').collect();
                let constant = match parts.as_slice() {
                    [_, _, "V", x, y, z] => match (x.parse(), y.parse(), z.parse()) {
                        (Ok(x), Ok(y), Ok(z)) => NativeConstant::Handle(Mc::Vec3([x, y, z])),
                        _ => continue,
                    },
                    [_, _, "I", id] => NativeConstant::Handle(Mc::Identifier((*id).to_owned())),
                    [_, _, "K", id] => NativeConstant::Handle(Mc::ResourceKey((*id).to_owned(), String::new())),
                    [_, _, "K", id, registry] => NativeConstant::Handle(Mc::ResourceKey((*id).to_owned(), (*registry).to_owned())),
                    [_, _, "N", number] => match number.parse() {
                        Ok(number) => NativeConstant::Int(number),
                        Err(_) => continue,
                    },
                    [_, _, "D", number] => match number.parse() {
                        Ok(number) => NativeConstant::Num(number),
                        Err(_) => continue,
                    },
                    _ => continue,
                };
                constants.insert((parts[0], parts[1]), constant);
            }
        }
        rt.state.native_constants = Some(constants);
    }
    let constant = rt.state.native_constants.as_ref().and_then(|constants| constants.get(&(class, field)).cloned())?;
    Some(match (constant, descriptor.as_bytes().first()) {
        (NativeConstant::Handle(handle), Some(b'L')) => value(handle),
        (NativeConstant::Int(number), Some(b'J')) => Value::J(number),
        (NativeConstant::Int(number), Some(b'I' | b'S' | b'B' | b'C' | b'Z')) => Value::I(number as i32),
        (NativeConstant::Num(number), Some(b'D')) => Value::D(number),
        (NativeConstant::Num(number), Some(b'F')) => Value::F(number as f32),
        _ => return None,
    })
}

pub fn get_static(rt: &mut Rt<'_>, class: &'static str, field: &'static str, descriptor: &str) -> JResult<Value> {
    if is_client_class(class) {
        return Err(client_class_error(rt, class));
    }
    // Brigadier's syntax exception is modelled, but the exception types it hands out are Brigadier's own code.
    if class == "com/mojang/brigadier/exceptions/CommandSyntaxException" {
        match field {
            "BUILT_IN_EXCEPTIONS" => {
                let types = rt.new_object("com/mojang/brigadier/exceptions/BuiltInExceptions")?;
                rt.invoke(Call::Special, "com/mojang/brigadier/exceptions/BuiltInExceptions", "<init>", "()V", &[Value::R(types.clone())])?;
                return Ok(Value::R(types));
            }
            "ENABLE_COMMAND_STACK_TRACES" => return Ok(Value::I(1)),
            "CONTEXT_AMOUNT" => return Ok(Value::I(10)),
            _ => {}
        }
    }
    if let Some(found) = static_value(class, field) {
        return Ok(found);
    }
    if let Some(found) = native_constant(rt, class, field, descriptor) {
        return Ok(found);
    }
    if let Some(found) = crate::text::get_static(class, field).or_else(|| crate::bignum::get_static(class, field)).or_else(|| crate::time::get_static(class, field)).or_else(|| crate::executor::get_static(class, field)) {
        return Ok(found);
    }
    // A constant of a vanilla registry holder class such as Items or Blocks.
    match class {
        "net/minecraft/world/item/Items" => return Ok(value(Mc::Item(registry_id(field)))),
        "net/minecraft/world/level/block/Blocks" => return Ok(value(Mc::Block(registry_id(field)))),
        "net/minecraft/ChatFormatting" => return Ok(value(Mc::Formatting(field.to_lowercase()))),
        "net/minecraft/world/InteractionResult" => return Ok(value(Mc::InteractionResult(field.to_owned()))),
        "net/minecraft/world/InteractionHand" => return Ok(value(Mc::InteractionHand(field == "MAIN_HAND"))),
        _ => {}
    }
    // Enum constants of loader and game classes (EnvType.SERVER, Dist.DEDICATED_SERVER, ...), interned by the caller.
    if descriptor == format!("L{class};") && (class.starts_with("net/fabricmc/") || class.starts_with("net/neoforged/") || class.starts_with("net/minecraftforge/")) {
        return Ok(value(Mc::MinecraftValue(leak(format!("{class}.{field}")))));
    }
    // Fabric's resource reloader keys are the vanilla reloaders' identifiers.
    if class.starts_with("net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys") {
        return Ok(value(Mc::Identifier(format!("minecraft:{}", field.to_lowercase()))));
    }
    if class.starts_with("net/fabricmc/fabric/api/") && descriptor == "Lnet/fabricmc/fabric/api/event/Event;" {
        let simple = class.rsplit('/').next().unwrap_or(class);
        return Ok(value(Mc::Event(format!("fabric:{simple}.{field}"))));
    }
    if descriptor.starts_with('L') && class.starts_with("net/minecraft/") {
        // Other registry constants (sounds, effects, entity types, ...) pass around as named values.
        return Ok(value(Mc::MinecraftValue(leak(format!("{class}.{field}")))));
    }
    // A constant object of a library class with no model (authlib's PropertyMap.EMPTY, say): an opaque stand-in,
    // so loading the class that reads it succeeds, and only a call on it fails, as a missing method would.
    if (descriptor.starts_with('L') || descriptor.starts_with('[')) && !class.starts_with("java/") {
        return Ok(Value::of(Obj::new(Kind::Opaque(format!("{class}.{field}")))));
    }
    Err(rt.unsupported(&format!("{class}.{field}")))
}

/// The static set-up of vanilla classes that are converted without their own (`VANILLA_REPLACED_INIT` in
/// calcite-modport): `Util`'s thread pools and file systems are the JVM's, so only the fields its methods use are
/// given values here.
pub fn replaced_init(rt: &mut Rt<'_>, class: &'static str) -> JResult<()> {
    if class == "net/minecraft/util/Util" {
        let nanos = |interface: &'static str, method: &'static str| {
            Value::of(Obj::new(Kind::Lambda(std::rc::Rc::new(crate::value::Lambda::new(
                interface,
                method,
                "()J",
                crate::value::Target::Outside { call: Call::Static, owner: "java/lang/System", name: "nanoTime", descriptor: "()J" },
                Vec::new(),
            )))))
        };
        rt.put_static(class, "LOGGER", value(Mc::Logger("Util".to_owned())))?;
        rt.put_static(class, "timeSource", nanos("net/minecraft/util/TimeSource$NanoTimeSource", "getAsLong"))?;
        rt.put_static(class, "INDIRECT_TIME_SOURCE", nanos("net/minecraft/util/TimeSource$NanoTimeSource", "getAsLong"))?;
        rt.put_static(class, "NIL_UUID", Value::of(Obj::new(Kind::Uuid(0))))?;
        // Work handed to Util's pools runs on the server thread, as executors do for converted mods.
        for pool in ["BACKGROUND_EXECUTOR", "IO_POOL", "DOWNLOAD_POOL"] {
            rt.put_static(class, pool, crate::executor::executor())?;
        }
    }
    Ok(())
}

pub(crate) fn leak(text: String) -> &'static str {
    // Names of classes and constants: kept once each, however often they are asked for.
    crate::cache::intern(&text)
}

pub fn static_value(class: &str, field: &str) -> Option<Value> {
    Some(match (class, field) {
        ("io/netty/util/CharsetUtil", charset) => Value::of(Obj::new(Kind::Opaque(format!("java/nio/charset/StandardCharsets.{charset}")))),
        ("java/util/Locale", _) | ("java/nio/ByteOrder", _) | ("java/nio/charset/StandardCharsets", _) | ("java/util/logging/Level", _) | ("java/math/RoundingMode", _) | ("java/nio/charset/CodingErrorAction", _) => Value::of(Obj::new(Kind::Opaque(format!("{class}.{field}")))),
        (class, field) if jdk::jdk_enum_constants(class).is_some_and(|names| names.contains(&field)) => Value::of(Obj::new(Kind::Opaque(format!("{class}.{field}")))),
        ("java/lang/Integer" | "java/lang/Long" | "java/lang/Boolean" | "java/lang/Double" | "java/lang/Float" | "java/lang/Void" | "java/lang/Byte" | "java/lang/Short" | "java/lang/Character", "TYPE") => Value::of(Obj::class(match class {
            "java/lang/Integer" => "int",
            "java/lang/Long" => "long",
            "java/lang/Boolean" => "boolean",
            "java/lang/Double" => "double",
            "java/lang/Float" => "float",
            "java/lang/Void" => "void",
            "java/lang/Byte" => "byte",
            "java/lang/Short" => "short",
            _ => "char",
        })),
        ("java/lang/System", "out" | "err") => Value::of(Obj::new(Kind::Opaque("java/io/PrintStream".to_owned()))),
        ("java/io/File", "separator") => string("/"),
        ("java/io/File", "pathSeparator") => string(":"),
        ("java/io/File", "separatorChar") => Value::I(i32::from(b'/')),
        ("java/io/File", "pathSeparatorChar") => Value::I(i32::from(b':')),
        ("java/lang/Boolean", "TRUE") => Value::of(Obj::new(Kind::Boxed(crate::value::Boxed::Bool(true)))),
        ("java/lang/Boolean", "FALSE") => Value::of(Obj::new(Kind::Boxed(crate::value::Boxed::Bool(false)))),
        ("java/util/Collections", "EMPTY_LIST") => jdk::new_list(Vec::new()),
        ("java/util/Collections", "EMPTY_MAP") => Value::of(Obj::new(Kind::Map(crate::value::JMap::new()))),
        ("java/util/Collections", "EMPTY_SET") => Value::of(Obj::new(Kind::Set(Vec::new()))),
        ("java/lang/String", "CASE_INSENSITIVE_ORDER") => Value::of(Obj::new(Kind::Comparator(vec![crate::value::CompareKey { extract: None, kind: b'C', nested: None, reversed: false }]))),
        ("net/neoforged/neoforge/common/NeoForge", "EVENT_BUS") | ("net/minecraftforge/common/MinecraftForge", "EVENT_BUS") => value(Mc::EventBus { game: true }),
        ("net/minecraft/core/BlockPos", "ZERO") => value(Mc::BlockPos([0, 0, 0])),
        ("net/minecraft/world/level/storage/LevelResource", field) => value(Mc::MinecraftValue(match field {
            "PLAYER_ADVANCEMENTS_DIR" => "advancements",
            "PLAYER_STATS_DIR" => "stats",
            "PLAYER_DATA_DIR" => "players/data",
            "PLAYER_OLD_DATA_DIR" => "playerdata",
            "LEVEL_DATA_FILE" => "level.dat",
            "OLD_LEVEL_DATA_FILE" => "level.dat_old",
            "ICON_FILE" => "icon.png",
            "LOCK_FILE" => "session.lock",
            "GENERATED_DIR" => "generated",
            "DATAPACK_DIR" => "datapacks",
            "MAP_RESOURCE_FILE" => "resources.zip",
            "ROOT" => ".",
            _ => return None,
        })),
        ("net/minecraft/world/phys/Vec3", "ZERO") => value(Mc::Vec3([0.0, 0.0, 0.0])),
        ("com/mojang/brigadier/context/StringRange", "EMPTY") => value(Mc::Range(0, 0)),
        ("net/minecraft/world/clock/ClockTimeMarkers", "DAY") => value(Mc::ResourceKey("minecraft:day".to_owned(), String::new())),
        ("net/minecraft/world/clock/ClockTimeMarkers", "NOON") => value(Mc::ResourceKey("minecraft:noon".to_owned(), String::new())),
        ("net/minecraft/world/clock/ClockTimeMarkers", "NIGHT") => value(Mc::ResourceKey("minecraft:night".to_owned(), String::new())),
        ("net/minecraft/world/clock/ClockTimeMarkers", "MIDNIGHT") => value(Mc::ResourceKey("minecraft:midnight".to_owned(), String::new())),
        ("net/minecraft/world/clock/ClockTimeMarkers", "WAKE_UP_FROM_SLEEP") => value(Mc::ResourceKey("minecraft:wake_up_from_sleep".to_owned(), String::new())),
        ("net/minecraft/world/clock/ClockTimeMarkers", "ROLL_VILLAGE_SIEGE") => value(Mc::ResourceKey("minecraft:roll_village_siege".to_owned(), String::new())),
        ("net/minecraft/world/phys/Vec3", "X_AXIS") => value(Mc::Vec3([1.0, 0.0, 0.0])),
        ("net/minecraft/world/phys/Vec3", "Y_AXIS") => value(Mc::Vec3([0.0, 1.0, 0.0])),
        ("net/minecraft/world/phys/Vec3", "Z_AXIS") => value(Mc::Vec3([0.0, 0.0, 1.0])),
        ("net/minecraft/world/item/ItemStack", "EMPTY") => value(Mc::ItemStack { item: "minecraft:air".to_owned(), count: 0 }),
        ("net/minecraft/world/level/Level", "OVERWORLD") => value(Mc::ResourceKey("minecraft:overworld".to_owned(), DIMENSION.to_owned())),
        ("net/minecraft/world/level/Level", "NETHER") => value(Mc::ResourceKey("minecraft:the_nether".to_owned(), DIMENSION.to_owned())),
        ("net/minecraft/world/level/Level", "END") => value(Mc::ResourceKey("minecraft:the_end".to_owned(), DIMENSION.to_owned())),
        ("net/minecraft/commands/Commands", "LEVEL_ALL") => value(Mc::Permission(0)),
        ("org/apache/logging/log4j/Level", level) => value(Mc::MinecraftValue(match level {
            "OFF" => "log4j.OFF",
            "FATAL" => "log4j.FATAL",
            "ERROR" => "log4j.ERROR",
            "WARN" => "log4j.WARN",
            "INFO" => "log4j.INFO",
            "DEBUG" => "log4j.DEBUG",
            "TRACE" => "log4j.TRACE",
            "ALL" => "log4j.ALL",
            _ => return None,
        })),
        ("net/minecraft/server/permissions/PermissionLevel", level) => value(Mc::Permission(match level {
            "ALL" => 0,
            "MODERATORS" => 1,
            "GAMEMASTERS" => 2,
            "ADMINS" => 3,
            "OWNERS" => 4,
            _ => return None,
        })),
        ("net/minecraft/commands/Commands", "LEVEL_MODERATORS") => value(Mc::Permission(1)),
        ("net/minecraft/commands/Commands", "LEVEL_GAMEMASTERS") => value(Mc::Permission(2)),
        ("net/minecraft/commands/Commands", "LEVEL_ADMINS") => value(Mc::Permission(3)),
        ("net/minecraft/commands/Commands", "LEVEL_OWNERS") => value(Mc::Permission(4)),
        ("net/minecraft/server/permissions/Permissions", "COMMANDS_MODERATOR") => value(Mc::Permission(1)),
        ("net/minecraft/server/permissions/Permissions", "COMMANDS_GAMEMASTER") => value(Mc::Permission(2)),
        ("net/minecraft/server/permissions/Permissions", "COMMANDS_ADMIN") => value(Mc::Permission(3)),
        ("net/minecraft/server/permissions/Permissions", "COMMANDS_OWNER") => value(Mc::Permission(4)),
        ("net/neoforged/api/distmarker/Dist", _) => value(Mc::Dist),
        ("net/fabricmc/fabric/api/event/Event", "DEFAULT_PHASE") => value(Mc::Identifier("fabric:default".to_owned())),
        _ => return None,
    })
}

pub fn get_field(rt: &mut Rt<'_>, owner: &str, name: &str, descriptor: &str, target: &Obj) -> JResult<Value> {
    let handle = target.as_mc();
    if let Some(found) = handle.as_ref().and_then(|handle| attachment(rt, handle, name)) {
        return Ok(found);
    }
    // A field a mixin adds, read before anything was stored: the mixin's field initializers (its constructor) run
    // once for this object, as they would when the game constructed it.
    if let Some(handle) = &handle
        && crate::mixin::initialize_fields(rt, handle, target, name)?
        && let Some(found) = attachment(rt, handle, name)
    {
        return Ok(found);
    }
    match (handle, name) {
        (Some(Mc::PacketListener(id)), "player") => Ok(value(Mc::Player(id))),
        (Some(Mc::Player(id)), "connection") => Ok(value(Mc::PacketListener(id))),
        (Some(Mc::Abilities(id)), field @ ("invulnerable" | "flying" | "mayfly" | "instabuild" | "mayBuild")) => {
            let abilities = rt.host.player_abilities(id).unwrap_or_default();
            Ok(boolean(match field {
                "invulnerable" => abilities.invulnerable,
                "flying" => abilities.flying,
                "mayfly" => abilities.may_fly,
                "instabuild" => abilities.instabuild,
                _ => abilities.may_build,
            }))
        }
        (Some(Mc::Player(id)), "gameMode") => Ok(value(Mc::PlayerGameMode(id))),
        (Some(Mc::Player(id)), "uuid") => Ok(Value::of(Obj::new(Kind::Uuid(id)))),
        (Some(Mc::Player(_)), "server") => Ok(value(Mc::Server)),
        (Some(Mc::Player(id)), "inventory") => Ok(value(Mc::Inventory(id))),
        (Some(Mc::Inventory(id)), "player") => Ok(value(Mc::Player(id))),
        (Some(Mc::Vec3([x, _, _])), "x") => Ok(Value::D(x)),
        (Some(Mc::Vec3([_, y, _])), "y") => Ok(Value::D(y)),
        (Some(Mc::Vec3([_, _, z])), "z") => Ok(Value::D(z)),
        (Some(handle), _) if rt.state.mixin_fields.contains(&(handle.class(), name.to_owned())) || rt.state.mixin_fields.iter().any(|(_, field)| field == name) => Ok(crate::rt::default_of(descriptor)),
        _ => Err(rt.unsupported(&format!("the field {owner}.{name}"))),
    }
}

/// Fields mixins add to game objects with `@Unique`, kept per object.
fn attachment(rt: &Rt<'_>, handle: &Mc, name: &str) -> Option<Value> {
    rt.state.attachments.get(&(handle.attachment_key(), name.to_owned())).cloned()
}

pub fn put_field(rt: &mut Rt<'_>, owner: &str, name: &str, target: &Obj, new_value: Value) -> JResult<()> {
    let Some(handle) = target.as_mc() else {
        return Err(rt.unsupported(&format!("writing the field {owner}.{name}")));
    };
    if let Mc::Abilities(id) = handle
        && matches!(name, "invulnerable" | "flying" | "mayfly" | "instabuild" | "mayBuild")
    {
        let mut abilities = rt.host.player_abilities(id).unwrap_or_default();
        let flag = new_value.z();
        match name {
            "invulnerable" => abilities.invulnerable = flag,
            "flying" => abilities.flying = flag,
            "mayfly" => abilities.may_fly = flag,
            "instabuild" => abilities.instabuild = flag,
            _ => abilities.may_build = flag,
        }
        rt.host.set_player_abilities(id, abilities);
        return Ok(());
    }
    rt.state.attachments.insert((handle.attachment_key(), name.to_owned()), new_value);
    Ok(())
}

// ---- calls ----

/// Calls a method outside the mod: the JDK subset, then the Minecraft bridge, walking up the owner's supertypes.
/// Classes only a game client has: using one on a dedicated server is a NoClassDefFoundError, as on the JVM.
pub fn is_client_class(class: &str) -> bool {
    class.starts_with("net/minecraft/client/") || class.starts_with("com/mojang/blaze3d/") || class.starts_with("org/lwjgl/")
}

pub fn client_class_error(rt: &Rt<'_>, class: &str) -> crate::rt::Thrown {
    rt.throwable("java/lang/NoClassDefFoundError", Some(format!("{class} (a game client class: not on a dedicated server)")))
}

pub fn call(rt: &mut Rt<'_>, call: Call, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    if is_client_class(owner) {
        return Err(client_class_error(rt, owner));
    }
    // Objects of classes outside the mod that have no model: constructing them gives an opaque object.
    if name == "<init>"
        && let Some(target) = args.first().and_then(Value::r)
    {
        let uninit = matches!(&*target.borrow(), Kind::Uninit(_));
        let instance = matches!(&*target.borrow(), Kind::Instance { .. });
        // A super constructor called by a mixin's constructor on a game object: the game built it already.
        if matches!(&*target.borrow(), Kind::Mc(_)) {
            return Ok(Value::Void);
        }
        if instance && !jdk::is_throwable(owner) {
            // A mod class's super constructor: a concrete JDK class gives it a base object; JDK collections otherwise
            // need nothing (their constructors would replace the object). `Enum`, `Record` and the like set it up.
            if crate::inherit::has_base(owner)
                && let Some(native) = resolve(rt, owner, name, descriptor)
            {
                return crate::inherit::construct_base(rt, owner, descriptor, native, args);
            }
            if owner.starts_with("java/util/") || owner.starts_with("java/io/") {
                return Ok(Value::Void);
            }
        }
        if let Some(native) = resolve(rt, owner, name, descriptor) {
            return run_native(native, rt, descriptor, args);
        }
        if uninit {
            // JDK value classes must be modelled: an opaque String or Integer would break every later call.
            if owner.starts_with("java/lang/") && !jdk::is_throwable(owner) {
                return Err(rt.unsupported(&format!("{owner}.<init>{descriptor}")));
            }
            target.replace(Kind::Opaque(owner.to_owned()));
            return Ok(Value::Void);
        }
        // A super constructor of a class the mod extends: nothing to set up on the Rust side.
        return Ok(Value::Void);
    }
    // Element methods of an annotation read through reflection.
    if call != Call::Static
        && let Some(receiver) = args.first().and_then(Value::r)
    {
        let annotation = match &*receiver.borrow() {
            Kind::Annotation(annotation) => Some(*annotation),
            _ => None,
        };
        if let Some(annotation) = annotation {
            return crate::reflect::annotation_call(rt, annotation, name, descriptor);
        }
    }
    // Methods a mod class inherits from a JDK class: run on its base object, or written over its own methods.
    if call != Call::Static
        && let Some(receiver) = args.first().and_then(Value::r)
        && matches!(&*receiver.borrow(), Kind::Instance { .. })
    {
        if let Some(base) = crate::inherit::base_of(&receiver) {
            let base_class = rt.class_name(&base);
            let native = resolve(rt, leak_class(&base_class), name, descriptor).or_else(|| resolve(rt, owner, name, descriptor));
            if let Some(native) = native {
                let mut on_base = args.to_vec();
                on_base[0] = Value::of(base);
                return run_native(native, rt, descriptor, &on_base);
            }
        } else {
            // `toString` and friends come from AbstractMap or AbstractCollection when the class extends them.
            let mut inherited_owner = owner;
            if owner == "java/lang/Object" && matches!(name, "toString" | "hashCode") {
                let class = rt.class_name_static(&receiver);
                let key = class.as_ptr() as usize;
                inherited_owner = match rt.state.object_methods_from.get(&key) {
                    Some(found) => found,
                    None => {
                        let found = if rt.is_subclass(class, "java/util/Map") {
                            "java/util/AbstractMap"
                        } else if rt.is_subclass(class, "java/util/Collection") {
                            "java/util/AbstractCollection"
                        } else {
                            owner
                        };
                        rt.state.object_methods_from.insert(key, found);
                        found
                    }
                };
            }
            if let Some(native) = crate::inherit::method(inherited_owner, name, descriptor) {
                return run_native(native, rt, descriptor, args);
            }
            // A method the mod class inherits from the game or JDK class it extends (SavedData.setDirty, say).
            let ancestor = rt.outside_ancestor_static(rt.class_name_static(&receiver));
            if ancestor != owner
                && let Some(native) = crate::inherit::method(ancestor, name, descriptor)
            {
                return run_native(native, rt, descriptor, args);
            }
            if ancestor != owner
                && let Some(native) = resolve(rt, ancestor, name, descriptor)
            {
                return run_native(native, rt, descriptor, args);
            }
        }
    }
    // The receiver's own class decides first, so a mod enum's toString reaches Enum.toString, not Object's.
    // (Not for Stack and Vector: they are plain lists underneath, whose push and pop would be a Deque's.)
    if call != Call::Static
        && !matches!(owner, "java/util/Stack" | "java/util/Vector" | "java/util/stream/Stream$Builder" | "java/util/stream/IntStream$Builder" | "java/util/stream/LongStream$Builder" | "java/util/stream/DoubleStream$Builder")
        && let Some(receiver) = args.first().and_then(Value::r)
    {
        let class = rt.class_name_static(&receiver);
        if class != owner
            && let Some(native) = resolve(rt, class, name, descriptor)
        {
            return run_native(native, rt, descriptor, args);
        }
    }
    if let Some(native) = resolve(rt, owner, name, descriptor) {
        return run_native(native, rt, descriptor, args);
    }
    // Methods a mixin added to a game class, called through the mixin's interface.
    if call != Call::Static
        && let Some(result) = crate::mixin::call_added(rt, owner, name, descriptor, args)
    {
        return result;
    }
    if rt.state.trace.is_some()
        && call != Call::Static
        && let Some(receiver) = args.first().and_then(Value::r)
    {
        eprintln!("[trace]   (no bridge for {owner}.{name} on a {} receiver: {:?})", rt.class_name(&receiver), &*receiver.borrow());
    }
    Err(rt.unsupported(&format!("{owner}.{name}{descriptor}")))
}

/// The native a virtual call on a receiver of class `class` (one of the JDK kinds `Rt::invoke_at` caches) reaches
/// through `call`: the receiver's class first, then the call's owner. `None` when `call` would take another path.
pub fn native_for_receiver(rt: &Rt<'_>, class: &'static str, owner: &'static str, name: &'static str, descriptor: &'static str) -> Option<Native> {
    if name == "<init>" || is_client_class(owner) || matches!(owner, "java/util/Stack" | "java/util/Vector" | "java/util/stream/Stream$Builder" | "java/util/stream/IntStream$Builder" | "java/util/stream/LongStream$Builder" | "java/util/stream/DoubleStream$Builder") {
        return None;
    }
    if class != owner
        && let Some(native) = resolve(rt, class, name, descriptor)
    {
        return Some(native);
    }
    resolve(rt, owner, name, descriptor)
}

/// Runs a native as `call` does.
pub fn run_cached_native(native: Native, rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    run_native(native, rt, descriptor, args)
}

fn leak_class(class: &str) -> &'static str {
    crate::cache::intern(class)
}

fn resolve(rt: &Rt<'_>, owner: &'static str, name: &'static str, descriptor: &'static str) -> Option<Native> {
    if let Some(found) = rt.state.natives_at.get([owner, name, descriptor]) {
        return found;
    }
    let found = match rt.state.natives_found.get(&[owner, name, descriptor]) {
        Some(found) => found,
        None => {
            let found = search_native(rt, owner, name, descriptor);
            rt.state.natives_found.insert(&[owner, name, descriptor], found);
            found
        }
    };
    rt.state.natives_at.insert([owner, name, descriptor], found);
    found
}

fn search_native(rt: &Rt<'_>, owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let mut pending = vec![owner.to_owned()];
    let mut seen = std::collections::HashSet::new();
    while let Some(class) = pending.pop() {
        if !seen.insert(class.clone()) {
            continue;
        }
        if let Some(native) = lookup(&class, name, descriptor) {
            return Some(native);
        }
        if let Some(info) = rt.state.class(&class) {
            pending.push(info.super_name.to_owned());
            pending.extend(info.interfaces.iter().map(|name| (*name).to_owned()));
        } else {
            pending.extend(jdk::supertypes(&class).iter().chain(supertypes(&class)).map(|name| (*name).to_owned()));
        }
    }
    if owner != "java/lang/Object" { lookup("java/lang/Object", name, descriptor) } else { None }
}

/// Finds the Rust version of a call outside the mod. Also used by the converter to report coverage.
pub fn lookup(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    jdk::lookup(owner, name, descriptor).or_else(|| minecraft(owner, name, descriptor))
}

/// Whether a static field read is answered by the bridge.
pub fn knows_static(class: &str, field: &str, descriptor: &str) -> bool {
    static_value(class, field).is_some()
        || crate::text::get_static(class, field).is_some()
        || crate::time::get_static(class, field).is_some()
        || crate::executor::get_static(class, field).is_some()
        || matches!(class, "java/util/Locale" | "java/nio/charset/StandardCharsets" | "java/util/concurrent/TimeUnit" | "java/util/logging/Level" | "java/math/RoundingMode")
        || field == "TYPE" && class.starts_with("java/lang/")
        || matches!(class, "net/minecraft/world/item/Items" | "net/minecraft/world/level/block/Blocks" | "net/minecraft/ChatFormatting" | "net/minecraft/world/InteractionResult" | "net/minecraft/world/InteractionHand")
        || (class.starts_with("net/fabricmc/fabric/api/") && descriptor == "Lnet/fabricmc/fabric/api/event/Event;")
        || (descriptor == format!("L{class};") && (class.starts_with("net/fabricmc/") || class.starts_with("net/neoforged/") || class.starts_with("net/minecraftforge/")))
        || (descriptor.starts_with('L') && class.starts_with("net/minecraft/"))
}

#[allow(clippy::too_many_lines)]
fn minecraft(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    if let Some(native) = crate::text::method(owner, name, descriptor).or_else(|| crate::reload::method(owner, name, descriptor)).or_else(|| crate::conditions::method(owner, name, descriptor)) {
        return Some(native);
    }
    if owner == "net/minecraft/util/Mth" {
        return crate::mth::method(name, descriptor);
    }
    if owner == "net/minecraft/nbt/NbtIo" {
        return crate::nbt::nbt_io_method(name, descriptor);
    }
    if owner == "net/minecraft/network/protocol/game/ClientboundBossEventPacket" {
        return crate::boss::packet_method(name);
    }
    if owner == "net/minecraft/server/level/ServerBossEvent" && name == "<init>" {
        let native: Native = |rt, descriptor, args| {
            let init = crate::boss::method("net/minecraft/world/BossEvent", "<init>").expect("BossEvent has a constructor");
            init(rt, descriptor, args)?;
            if let Some(obj) = args[0].r() {
                crate::boss::mark_server(&obj);
            }
            Ok(Value::Void)
        };
        return Some(native);
    }
    if let Some(native) = crate::codecs::method(owner, name) {
        return Some(native);
    }
    if let Some(native) = crate::boss::method(owner, name) {
        return Some(native);
    }
    let native: Native = match (family(owner), name) {
        // ---- logging ----
        (Family::Logger, "getLogger") => |_, descriptor, args| {
            let name = match args.first().and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Str(text) => text.clone(),
                    Kind::Class(class) => class.rsplit('/').next().unwrap_or_default().to_owned(),
                    _ => "mod".to_owned(),
                },
                None if descriptor.starts_with("()") => "mod".to_owned(),
                None => "mod".to_owned(),
            };
            Ok(value(Mc::Logger(name)))
        },
        (Family::Logger, "info") => |rt, _, args| logger_call(rt, LogLevel::Info, args),
        (Family::Logger, "warn") => |rt, _, args| logger_call(rt, LogLevel::Warn, args),
        (Family::Logger, "error" | "fatal") => |rt, _, args| logger_call(rt, LogLevel::Error, args),
        (Family::Logger, "debug" | "trace") => |rt, _, args| logger_call(rt, LogLevel::Debug, args),
        (Family::Logger, "log") => |rt, _, args| {
            // `log(Level, message, args...)`: the level comes first.
            let level = match args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()) {
                Some(Mc::MinecraftValue(level)) => match level {
                    "log4j.ERROR" | "log4j.FATAL" => LogLevel::Error,
                    "log4j.WARN" => LogLevel::Warn,
                    "log4j.DEBUG" | "log4j.TRACE" | "log4j.ALL" => LogLevel::Debug,
                    _ => LogLevel::Info,
                },
                _ => LogLevel::Info,
            };
            let mut rest = vec![args[0].clone()];
            rest.extend_from_slice(&args[2..]);
            logger_call(rt, level, &rest)
        },
        (Family::Logger, "isEnabled") => |_, _, args| Ok(boolean(!matches!(args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()), Some(Mc::MinecraftValue("log4j.DEBUG" | "log4j.TRACE"))))),
        (Family::Logger, "isDebugEnabled" | "isTraceEnabled") => |_, _, _| Ok(boolean(false)),
        (Family::Logger, "isInfoEnabled" | "isWarnEnabled" | "isErrorEnabled") => |_, _, _| Ok(boolean(true)),
        // java.util.logging: warning and severe, fine and finer, and isLoggable.
        (Family::Logger, "warning") => |rt, _, args| logger_call(rt, LogLevel::Warn, args),
        (Family::Logger, "severe") => |rt, _, args| logger_call(rt, LogLevel::Error, args),
        (Family::Logger, "config" | "fine" | "finer" | "finest") => |rt, _, args| logger_call(rt, LogLevel::Debug, args),
        (Family::Logger, "isLoggable") => |_, _, _| Ok(boolean(true)),
        (Family::Logger, "setLevel" | "setUseParentHandlers" | "addHandler") => |_, _, _| Ok(Value::Void),
        (Family::Logger, "getName") => |rt, _, args| match this(rt, args)? {
            Mc::Logger(name) => Ok(string(name)),
            _ => Ok(string("mod")),
        },

        // ---- players and entities ----
        (Family::Player, "getName" | "getDisplayName") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let name = rt.host.player_name(id).unwrap_or_default();
            Ok(component(Text::literal(name)))
        },
        (Family::Player, "getScoreboardName" | "getPlainTextName") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(string(rt.host.player_name(id).unwrap_or_default()))
        },
        (Family::Player, "getGameProfile") => |rt, _, args| Ok(value(Mc::GameProfile(player_of(rt, args, 0)?))),
        (Family::GameProfile, "name" | "getName") => |rt, _, args| {
            let id = player_of_profile(rt, args)?;
            Ok(string(rt.host.player_name(id).unwrap_or_default()))
        },
        (Family::GameProfile, "id" | "getId") => |rt, _, args| Ok(Value::of(Obj::new(Kind::Uuid(player_of_profile(rt, args)?)))),
        (Family::Player, "getUUID") => |rt, _, args| Ok(Value::of(Obj::new(Kind::Uuid(player_of(rt, args, 0)?)))),
        (Family::Player, "getStringUUID") => |rt, _, args| Ok(string(jdk::uuid_text(player_of(rt, args, 0)?))),
        (Family::Player, "sendSystemMessage") => |rt, descriptor, args| {
            let id = player_of(rt, args, 0)?;
            let text = text_of(rt, &args[1]);
            let overlay = descriptor.contains("Z)") && args.get(2).is_some_and(Value::z);
            rt.host.tell(id, &text, overlay);
            Ok(Value::Void)
        },
        (Family::Player, "displayClientMessage") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let text = text_of(rt, &args[1]);
            rt.host.tell(id, &text, args.get(2).is_some_and(Value::z));
            Ok(Value::Void)
        },
        (Family::Player, "getInventory") => |rt, _, args| Ok(value(Mc::Inventory(player_of(rt, args, 0)?))),
        (Family::Player, "addItem") => |rt, _, args| give_stack(rt, player_of(rt, args, 0)?, &args[1]),
        (Family::Player, "blockPosition") => |rt, _, args| player_block(rt, args, 0),
        (Family::Player, "getOnPos" | "getBlockPosBelowThatAffectsMyMovement") => |rt, _, args| player_block(rt, args, 1),
        (Family::Player, "position") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(value(Mc::Vec3(rt.host.player_position(id).map_or([0.0; 3], |(position, _)| position))))
        },
        (Family::Player, "getX") => |rt, _, args| player_axis(rt, args, 0),
        (Family::Player, "getY") => |rt, _, args| player_axis(rt, args, 1),
        (Family::Player, "getZ") => |rt, _, args| player_axis(rt, args, 2),
        (Family::Player, "level" | "getLevel" | "serverLevel" | "level$") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(value(Mc::Level(rt.host.player_position(id).map_or_else(|| "minecraft:overworld".to_owned(), |(_, dimension)| dimension))))
        },
        (Family::Player, "getServer" | "server") => |_, _, _| Ok(value(Mc::Server)),
        (Family::Player, "getHealth") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(Value::F(rt.host.player_health(id).unwrap_or(0.0)))
        },
        (Family::Player, "getMaxHealth") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(Value::F(rt.host.player_max_health(id).unwrap_or(20.0)))
        },
        (Family::Player, "isDeadOrDying") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(boolean(rt.host.player_health(id).is_none_or(|health| health <= 0.0)))
        },
        (Family::Player, "isAlive") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(boolean(rt.host.player_health(id).is_some_and(|health| health > 0.0)))
        },
        (Family::Player, "teleportTo") => |rt, descriptor, args| {
            // teleportTo(x, y, z), or teleportTo(level, x, y, z, [relatives,] yaw, pitch[, setCamera]).
            let id = player_of(rt, args, 0)?;
            let name = rt.host.player_name(id).unwrap_or_default();
            let parameters = crate::descriptor::parameters(descriptor);
            let with_level = parameters.first().is_some_and(|first| first.contains("Level;"));
            let start = if with_level { 2 } else { 1 };
            let position = format!("{} {} {}", args[start].d(), args[start + 1].d(), args[start + 2].d());
            let floats: Vec<f32> = parameters.iter().zip(&args[1..]).filter(|(parameter, _)| **parameter == "F").map(|(_, value)| value.f()).collect();
            let rotation = if floats.len() >= 2 { format!(" {} {}", floats[0], floats[1]) } else { String::new() };
            let command = if with_level {
                let dimension = dimension_of(rt, args, 1)?;
                format!("execute in {dimension} run tp {name} {position}{rotation}")
            } else {
                format!("tp {name} {position}{rotation}")
            };
            rt.host.run_command(&Sender::Console, &command);
            Ok(if descriptor.ends_with(")Z") { boolean(true) } else { Value::Void })
        },
        (Family::Player, "getYRot" | "getVisualRotationYInDegrees") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(Value::F(rt.host.player_rotation(id).map_or(0.0, |rotation| rotation[0])))
        },
        (Family::Player, "getXRot") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(Value::F(rt.host.player_rotation(id).map_or(0.0, |rotation| rotation[1])))
        },
        (Family::Player, "getYHeadRot") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(Value::F(rt.host.player_rotation(id).map_or(0.0, |rotation| rotation[2])))
        },
        (Family::Player, "kill" | "discard") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let name = rt.host.player_name(id).unwrap_or_default();
            rt.host.run_command(&Sender::Console, &format!("kill {name}"));
            Ok(Value::Void)
        },
        (Family::Player, "hasPermissions" | "permissions") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let level = rt.host.permission_level(&Sender::Player(id));
            Ok(if args.len() > 1 { boolean(level >= args[1].i()) } else { value(Mc::Permission(level)) })
        },
        (Family::Player, "createCommandSourceStack") => |rt, _, args| Ok(value(Mc::Source(Sender::Player(player_of(rt, args, 0)?)))),
        (Family::Player, "isSpectator") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(boolean(rt.host.player_game_mode(id).as_deref() == Some("spectator")))
        },
        (Family::Player, "isCreative") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            Ok(boolean(rt.host.player_game_mode(id).as_deref() == Some("creative")))
        },
        (Family::Player, "gameMode") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let mode = rt.host.player_game_mode(id).unwrap_or_else(|| "survival".to_owned());
            game_type(rt, &mode)
        },
        (Family::Player, "setGameMode") => |rt, descriptor, args| {
            let id = player_of(rt, args, 0)?;
            let mode = game_type_name(&args[1]);
            let changed = rt.host.player_game_mode(id).as_deref() != Some(mode.as_str());
            let name = rt.host.player_name(id).unwrap_or_default();
            rt.host.run_command(&Sender::Console, &format!("gamemode {mode} {name}"));
            Ok(if descriptor.ends_with(")Z") { boolean(changed) } else { Value::Void })
        },
        (Family::Player, "isShiftKeyDown" | "isSleeping" | "isFallFlying") => |_, _, _| Ok(boolean(false)),
        (Family::Player, "equals") => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),
        (Family::Player, "hashCode") => |rt, _, args| jdk::hash_code(rt, &args[0]).map(Value::I),
        (Family::PacketListener, "getPlayer" | "player") => |rt, _, args| Ok(value(Mc::Player(player_of(rt, args, 0)?))),
        (Family::PacketListener, "disconnect") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let name = rt.host.player_name(id).unwrap_or_default();
            let reason = text_of(rt, &args[1]).plain();
            rt.host.run_command(&Sender::Console, &format!("kick {name} {reason}"));
            Ok(Value::Void)
        },
        (Family::Inventory, "add" | "placeItemBackInInventory") => |rt, _, args| give_stack(rt, player_of(rt, args, 0)?, args.last().unwrap_or(&Value::Void)),
        (Family::Inventory, "contains") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let item = block_id(rt, args, 1)?;
            Ok(boolean(rt.host.count_item(id, &item) > 0))
        },
        (Family::Inventory, "countItem") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let item = block_id(rt, args, 1)?;
            Ok(Value::I(rt.host.count_item(id, &item)))
        },
        (Family::Inventory, "clearContent") => |rt, _, args| {
            let id = player_of(rt, args, 0)?;
            let name = rt.host.player_name(id).unwrap_or_default();
            rt.host.run_command(&Sender::Console, &format!("clear {name}"));
            Ok(Value::Void)
        },

        // ---- items and blocks ----
        (Family::ItemStack, "<init>") => |rt, descriptor, args| {
            let item = block_id(rt, args, 1)?;
            let count = if descriptor.contains("I)") { args[2].i() } else { 1 };
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::ItemStack { item, count }));
            }
            Ok(Value::Void)
        },
        (Family::ItemStack, "getCount") => |rt, _, args| match this(rt, args)? {
            Mc::ItemStack { count, .. } => Ok(Value::I(count)),
            _ => Ok(Value::I(0)),
        },
        (Family::ItemStack, "setCount") => |rt, _, args| stack_count(rt, args, |_, value| value),
        (Family::ItemStack, "grow") => |rt, _, args| stack_count(rt, args, |count, value| count + value),
        (Family::ItemStack, "shrink") => |rt, _, args| stack_count(rt, args, |count, value| count - value),
        (Family::ItemStack, "getItem") => |rt, _, args| Ok(value(Mc::Item(block_id(rt, args, 0)?))),
        (Family::ItemStack, "isEmpty") => |rt, _, args| match this(rt, args)? {
            Mc::ItemStack { item, count } => Ok(boolean(count <= 0 || item == "minecraft:air")),
            _ => Ok(boolean(true)),
        },
        (Family::ItemStack | Family::BlockState, "is") => |rt, _, args| {
            let own = block_id(rt, args, 0)?;
            let other = block_id(rt, args, 1).unwrap_or_default();
            Ok(boolean(own == other))
        },
        (Family::ItemStack, "copy") => |rt, _, args| Ok(value(this(rt, args)?)),
        (Family::ItemStack, "getHoverName" | "getItemName") => |rt, _, args| {
            let item = block_id(rt, args, 0)?;
            Ok(component(Text::translatable(format!("item.{}", item.replace(':', ".")), Vec::new())))
        },
        (Family::Item | Family::Block | Family::ItemLike, "asItem") => |rt, _, args| Ok(value(Mc::Item(block_id(rt, args, 0)?))),
        (Family::Item, "getDefaultInstance") => |rt, _, args| Ok(value(Mc::ItemStack { item: block_id(rt, args, 0)?, count: 1 })),
        (Family::Item | Family::Block, "toString" | "getDescriptionId") => |rt, _, args| Ok(string(block_id(rt, args, 0)?)),
        (Family::Block, "defaultBlockState") => |rt, _, args| Ok(value(Mc::BlockState(block_id(rt, args, 0)?))),
        (Family::Block, "getName") => |rt, _, args| {
            let id = block_id(rt, args, 0)?;
            Ok(component(Text::translatable(format!("block.{}", id.replace(':', ".")), Vec::new())))
        },
        (Family::BlockState, "getBlock") => |rt, _, args| Ok(value(Mc::Block(block_id(rt, args, 0)?))),
        (Family::BlockState, "isAir") => |rt, _, args| Ok(boolean(matches!(block_id(rt, args, 0)?.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"))),

        // ---- positions ----
        (Family::BlockPos, "<init>") => |_, descriptor, args| {
            let position = if descriptor.starts_with("(DDD)") {
                [args[1].d().floor() as i32, args[2].d().floor() as i32, args[3].d().floor() as i32]
            } else {
                [args[1].i(), args[2].i(), args[3].i()]
            };
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::BlockPos(position)));
            }
            Ok(Value::Void)
        },
        (Family::BlockPos, "containing") => |rt, descriptor, args| {
            // containing(x, y, z) or containing(Position).
            let [x, y, z] = if descriptor.starts_with("(DDD)") { [args[0].d(), args[1].d(), args[2].d()] } else { vec_of(rt, args, 0)? };
            Ok(value(Mc::BlockPos([x.floor() as i32, y.floor() as i32, z.floor() as i32])))
        },
        (Family::BlockPos, "getX") => |rt, _, args| Ok(Value::I(position_of(rt, args, 0)?[0])),
        (Family::BlockPos, "getY") => |rt, _, args| Ok(Value::I(position_of(rt, args, 0)?[1])),
        (Family::BlockPos, "getZ") => |rt, _, args| Ok(Value::I(position_of(rt, args, 0)?[2])),
        (Family::BlockPos, "above") => |rt, descriptor, args| step(rt, descriptor, args, [0, 1, 0]),
        (Family::BlockPos, "below") => |rt, descriptor, args| step(rt, descriptor, args, [0, -1, 0]),
        (Family::BlockPos, "north") => |rt, descriptor, args| step(rt, descriptor, args, [0, 0, -1]),
        (Family::BlockPos, "south") => |rt, descriptor, args| step(rt, descriptor, args, [0, 0, 1]),
        (Family::BlockPos, "east") => |rt, descriptor, args| step(rt, descriptor, args, [1, 0, 0]),
        (Family::BlockPos, "west") => |rt, descriptor, args| step(rt, descriptor, args, [-1, 0, 0]),
        (Family::BlockPos, "offset") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?;
            let [dx, dy, dz] = if args.len() == 2 { position_of(rt, args, 1)? } else { [args[1].i(), args[2].i(), args[3].i()] };
            Ok(value(Mc::BlockPos([x + dx, y + dy, z + dz])))
        },
        (Family::BlockPos, "distSqr" | "distToCenterSqr") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?;
            let [ox, oy, oz] = position_of(rt, args, 1)?;
            let (dx, dy, dz) = (f64::from(x - ox), f64::from(y - oy), f64::from(z - oz));
            Ok(Value::D(dx * dx + dy * dy + dz * dz))
        },
        (Family::BlockPos, "toShortString") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?;
            Ok(string(format!("{x}, {y}, {z}")))
        },
        (Family::BlockPos, "immutable") => |_, _, args| Ok(args[0].clone()),
        (Family::BlockPos, "getCenter") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?;
            Ok(value(Mc::Vec3([f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5])))
        },
        (Family::BlockPos | Family::Vec3, "equals") => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),
        (Family::BlockPos | Family::Vec3, "hashCode") => |rt, _, args| jdk::hash_code(rt, &args[0]).map(Value::I),
        (Family::Vec3, "<init>") => |_, _, args| {
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::Vec3([args[1].d(), args[2].d(), args[3].d()])));
            }
            Ok(Value::Void)
        },
        (Family::Vec3, "x") => |rt, _, args| vec_axis(rt, args, 0),
        (Family::Vec3, "y") => |rt, _, args| vec_axis(rt, args, 1),
        (Family::Vec3, "z") => |rt, _, args| vec_axis(rt, args, 2),
        // Vector arithmetic, as vanilla's Vec3 does it: a vector argument, or three components.
        (Family::Vec3, "add") => |rt, descriptor, args| vec_combine(rt, descriptor, args, |a, b| a + b),
        (Family::Vec3, "subtract") => |rt, descriptor, args| vec_combine(rt, descriptor, args, |a, b| a - b),
        (Family::Vec3, "multiply") => |rt, descriptor, args| vec_combine(rt, descriptor, args, |a, b| a * b),
        // Rotations about an axis, with Mth's table sines as vanilla's Vec3 uses them.
        (Family::Vec3, "xRot") => |rt, _, args| vec_rotate(rt, args, |[x, y, z], cos, sin| [x, y * cos + z * sin, z * cos - y * sin]),
        (Family::Vec3, "yRot") => |rt, _, args| vec_rotate(rt, args, |[x, y, z], cos, sin| [x * cos + z * sin, y, z * cos - x * sin]),
        (Family::Vec3, "zRot") => |rt, _, args| vec_rotate(rt, args, |[x, y, z], cos, sin| [x * cos + y * sin, y * cos - x * sin, z]),
        (Family::Vec3, "vectorTo") => |rt, _, args| {
            let (a, b) = (vec_of(rt, args, 0)?, vec_of(rt, args, 1)?);
            Ok(value(Mc::Vec3([b[0] - a[0], b[1] - a[1], b[2] - a[2]])))
        },
        (Family::Vec3, "scale") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            let factor = args[1].d();
            Ok(value(Mc::Vec3([a[0] * factor, a[1] * factor, a[2] * factor])))
        },
        (Family::Vec3, "reverse") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            Ok(value(Mc::Vec3([-a[0], -a[1], -a[2]])))
        },
        (Family::Vec3, "normalize") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            let length = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            Ok(value(Mc::Vec3(if length < 1.0e-5 { [0.0; 3] } else { [a[0] / length, a[1] / length, a[2] / length] })))
        },
        (Family::Vec3, "dot") => |rt, _, args| {
            let (a, b) = (vec_of(rt, args, 0)?, vec_of(rt, args, 1)?);
            Ok(Value::D(a[0] * b[0] + a[1] * b[1] + a[2] * b[2]))
        },
        (Family::Vec3, "cross") => |rt, _, args| {
            let (a, b) = (vec_of(rt, args, 0)?, vec_of(rt, args, 1)?);
            Ok(value(Mc::Vec3([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]])))
        },
        (Family::Vec3, "length") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            Ok(Value::D((a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()))
        },
        (Family::Vec3, "lengthSqr") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            Ok(Value::D(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]))
        },
        (Family::Vec3, "horizontalDistance") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            Ok(Value::D((a[0] * a[0] + a[2] * a[2]).sqrt()))
        },
        (Family::Vec3, "horizontalDistanceSqr") => |rt, _, args| {
            let a = vec_of(rt, args, 0)?;
            Ok(Value::D(a[0] * a[0] + a[2] * a[2]))
        },
        (Family::Vec3, "distanceToSqr") => |rt, descriptor, args| {
            let a = vec_of(rt, args, 0)?;
            let b = if descriptor.starts_with("(DDD)") { [args[1].d(), args[2].d(), args[3].d()] } else { vec_of(rt, args, 1)? };
            Ok(Value::D((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)))
        },
        (Family::Vec3, "closerThan") => |rt, _, args| {
            let (a, b) = (vec_of(rt, args, 0)?, vec_of(rt, args, 1)?);
            Ok(boolean((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2) < args[2].d() * args[2].d()))
        },
        (Family::Vec3, "with" | "get") => |rt, _, args| {
            // Axis arguments are the game's Direction$Axis enum; its ordinal is X, Y, Z.
            let axis = match args[1].r() {
                Some(obj) => crate::jdk::text_of(rt, &obj),
                None => return Err(rt.null_pointer()),
            };
            let index = match axis.as_str() { "x" | "X" => 0, "y" | "Y" => 1, _ => 2 };
            let mut a = vec_of(rt, args, 0)?;
            if args.len() > 2 {
                a[index] = args[2].d();
                Ok(value(Mc::Vec3(a)))
            } else {
                Ok(Value::D(a[index]))
            }
        },
        (Family::Vec3, "atCenterOf") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?.map(f64::from);
            Ok(value(Mc::Vec3([x + 0.5, y + 0.5, z + 0.5])))
        },
        (Family::Vec3, "atBottomCenterOf") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?.map(f64::from);
            Ok(value(Mc::Vec3([x + 0.5, y, z + 0.5])))
        },
        (Family::Vec3, "atLowerCornerOf") => |rt, _, args| Ok(value(Mc::Vec3(position_of(rt, args, 0)?.map(f64::from)))),
        (Family::Vec3, "upFromBottomCenterOf") => |rt, _, args| {
            let [x, y, z] = position_of(rt, args, 0)?.map(f64::from);
            Ok(value(Mc::Vec3([x + 0.5, y + args[1].d(), z + 0.5])))
        },
        (Family::Vec3, "distanceTo") => |rt, _, args| {
            let (Mc::Vec3(a), Mc::Vec3(b)) = (this(rt, args)?, handle(rt, args, 1)?) else {
                return Ok(Value::D(0.0));
            };
            Ok(Value::D(((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()))
        },

        // ---- levels ----
        (Family::Level, "getServer") => |_, _, _| Ok(value(Mc::Server)),
        (Family::Level, "isClientSide" | "isClientSide$") => |_, _, _| Ok(boolean(false)),
        (Family::Level, "dimension") => |rt, _, args| Ok(value(Mc::ResourceKey(dimension_of(rt, args, 0)?, DIMENSION.to_owned()))),
        (Family::Level, "getBlockState") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            let position = position_of(rt, args, 1)?;
            Ok(value(Mc::BlockState(rt.host.block(&dimension, position))))
        },
        (Family::Level, "setBlockAndUpdate" | "setBlock") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            let position = position_of(rt, args, 1)?;
            let block = block_id(rt, args, 2)?;
            Ok(boolean(rt.host.set_block(&dimension, position, &block)))
        },
        (Family::Level, "removeBlock" | "destroyBlock") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            let position = position_of(rt, args, 1)?;
            Ok(boolean(rt.host.set_block(&dimension, position, "minecraft:air")))
        },
        (Family::Level, "getDayTime" | "getGameTime") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            Ok(Value::J(rt.host.day_time(&dimension)))
        },
        (Family::Level, "players") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            let players = rt.host.players();
            let mut found = Vec::new();
            for id in players {
                if rt.host.player_position(id).is_some_and(|(_, at)| at == dimension) {
                    found.push(value(Mc::Player(id)));
                }
            }
            Ok(jdk::new_list(found))
        },
        (Family::ResourceKey, "identifier" | "location") => |rt, _, args| match this(rt, args)? {
            Mc::ResourceKey(id, _) => Ok(value(Mc::Identifier(id))),
            _ => Ok(Value::null()),
        },
        (Family::ResourceKey, "registry") => |rt, _, args| match this(rt, args)? {
            Mc::ResourceKey(_, registry) => Ok(value(Mc::Identifier(registry))),
            _ => Ok(Value::null()),
        },
        (Family::ResourceKey, "registryKey") => |rt, _, args| match this(rt, args)? {
            Mc::ResourceKey(_, registry) => Ok(value(Mc::ResourceKey(registry, ROOT.to_owned()))),
            _ => Ok(Value::null()),
        },
        (Family::ResourceKey, "isFor") => |rt, _, args| match (this(rt, args)?, handle(rt, args, 1)?) {
            (Mc::ResourceKey(_, registry), Mc::ResourceKey(other, _)) => Ok(boolean(registry == other)),
            _ => Ok(boolean(false)),
        },
        (Family::ResourceKey, "equals") => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),

        // ---- identifiers ----
        (Family::Identifier, "fromNamespaceAndPath" | "tryBuild") => |_, _, args| Ok(value(Mc::Identifier(format!("{}:{}", arg_str(args, 0).unwrap_or_default(), arg_str(args, 1).unwrap_or_default())))),
        (Family::Identifier, "withDefaultNamespace") => |_, _, args| Ok(value(Mc::Identifier(format!("minecraft:{}", arg_str(args, 0).unwrap_or_default())))),
        (Family::Identifier, "parse" | "tryParse") => |_, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            Ok(value(Mc::Identifier(if text.contains(':') { text } else { format!("minecraft:{text}") })))
        },
        (Family::Identifier, "withSuffix") => |rt, _, args| {
            let id = this(rt, args)?.text();
            Ok(value(Mc::Identifier(format!("{id}{}", arg_str(args, 1).unwrap_or_default()))))
        },
        (Family::Identifier, "withPrefix") => |rt, _, args| {
            let id = this(rt, args)?.text();
            let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
            Ok(value(Mc::Identifier(format!("{namespace}:{}{path}", arg_str(args, 1).unwrap_or_default()))))
        },
        (Family::Identifier, "withPath") => |rt, descriptor, args| {
            let id = this(rt, args)?.text();
            let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
            let new_path = if descriptor.starts_with("(Ljava/lang/String;)") {
                arg_str(args, 1).unwrap_or_default()
            } else {
                let operator = args[1].r().ok_or_else(|| rt.null_pointer())?;
                let changed = rt.call_functional(&operator, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[string(path)])?;
                changed.r().and_then(|obj| obj.as_str()).unwrap_or_default()
            };
            Ok(value(Mc::Identifier(format!("{namespace}:{new_path}"))))
        },
        (Family::Identifier, "toLanguageKey") => |rt, descriptor, args| {
            let id = this(rt, args)?.text();
            let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
            let key = format!("{namespace}.{}", path.replace('/', "."));
            Ok(string(match (arg_str(args, 1), descriptor.contains("Ljava/lang/String;Ljava/lang/String;")) {
                (Some(prefix), true) => format!("{prefix}.{key}.{}", arg_str(args, 2).unwrap_or_default()),
                (Some(prefix), false) => format!("{prefix}.{key}"),
                (None, _) => key,
            }))
        },
        (Family::Identifier, "toDebugFileName") => |rt, _, args| Ok(string(this(rt, args)?.text().replace([':', '/'], "_"))),
        (Family::Identifier, "compareTo") => |rt, _, args| {
            let left = this(rt, args)?.text();
            let right = handle(rt, args, 1)?.text();
            Ok(Value::I(left.cmp(&right) as i32))
        },
        (Family::Identifier, "getNamespace") => |rt, _, args| Ok(string(identifier_part(rt, args, 0)?)),
        (Family::Identifier, "getPath") => |rt, _, args| Ok(string(identifier_part(rt, args, 1)?)),
        (Family::Identifier, "toString") => |rt, _, args| Ok(string(this(rt, args)?.text())),
        // The path alone for the default namespace, as command feedback and game rule names print it.
        (Family::Identifier, "toShortString") => |rt, _, args| {
            let text = this(rt, args)?.text();
            Ok(string(text.strip_prefix("minecraft:").map_or_else(|| text.clone(), str::to_owned)))
        },
        (Family::Identifier, "equals") => |rt, _, args| jdk::equals(rt, &args[0], &args[1]).map(boolean),
        (Family::Identifier, "hashCode") => |rt, _, args| jdk::hash_code(rt, &args[0]).map(Value::I),

        // ---- the server ----
        (Family::Server, "getPlayerList") => |_, _, _| Ok(value(Mc::PlayerList)),
        (Family::Server, "getTickCount") => |rt, _, _| Ok(Value::I(rt.host.tick_count() as i32)),
        (Family::Server, "getCommands") => |_, _, _| Ok(value(Mc::Commands)),
        (Family::Server, "createCommandSourceStack") => |_, _, _| Ok(value(Mc::Source(Sender::Console))),
        (Family::Server, "overworld") => |_, _, _| Ok(value(Mc::Level("minecraft:overworld".to_owned()))),
        (Family::Server, "getLevel") => |rt, _, args| Ok(value(Mc::Level(dimension_of(rt, args, 1)?))),
        (Family::Server, "getPlayerCount") => |rt, _, _| Ok(Value::I(rt.host.players().len() as i32)),
        (Family::Server, "isDedicatedServer" | "isRunning" | "isSameThread" | "isPublished" | "isReady") => |_, _, _| Ok(boolean(true)),
        (Family::Server, "isSingleplayer" | "isStopped" | "isCurrentlySaving" | "isPaused" | "isDemo" | "isResourcePackRequired" | "isCommandBlockEnabled" | "isSingleplayerOwner") => |_, _, _| Ok(boolean(false)),
        (Family::Server, "isFlightAllowed") => |rt, _, _| Ok(boolean(rt.host.server_info().allow_flight)),
        (Family::Server, "getMotd") => |rt, _, _| Ok(string(rt.host.server_info().motd)),
        (Family::Server, "getPort") => |rt, _, _| Ok(Value::I(rt.host.server_info().port)),
        (Family::Server, "getMaxPlayers") => |rt, _, _| Ok(Value::I(rt.host.server_info().max_players)),
        (Family::Server, "isHardcore") => |rt, _, _| Ok(boolean(rt.host.server_info().hardcore)),
        (Family::Server, "usesAuthentication") => |rt, _, _| Ok(boolean(rt.host.server_info().online_mode)),
        (Family::Server, "isEnforceWhitelist") => |rt, _, _| Ok(boolean(rt.host.server_info().enforce_whitelist)),
        (Family::Server, "getSpawnProtectionRadius") => |rt, _, _| Ok(Value::I(rt.host.server_info().spawn_protection)),
        (Family::Server, "getServerVersion") => |_, _, _| Ok(string("26.3")),
        (Family::Server, "getServerModName") => |_, _, _| Ok(string("calcite")),
        (Family::Server, "getPlayerNames") => |rt, _, _| {
            let names: Vec<Ref> = rt.host.players().into_iter().map(|id| Some(Obj::string(rt.host.player_name(id).unwrap_or_default()))).collect();
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/String".to_owned(), names)))))
        },
        (Family::Server, "getServerDirectory") => |_, _, _| Ok(crate::io::path_value(std::path::PathBuf::from("."))),
        (Family::Server, "getWorldPath") => |rt, _, args| {
            let level = rt.host.server_info().level_name;
            let resource = args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()).map(|handle| handle.text()).unwrap_or_default();
            let resource = resource.trim_start_matches('.').trim_start_matches('/');
            Ok(crate::io::path_value(std::path::Path::new(&level).join(resource)))
        },
        (Family::Server, "getAllLevels") => |rt, _, _| Ok(jdk::new_list(rt.host.server_info().dimensions.into_iter().map(|dimension| value(Mc::Level(dimension))).collect())),
        (Family::Server, "levelKeys") => |rt, _, _| Ok(Value::of(Obj::new(Kind::Set(rt.host.server_info().dimensions.into_iter().map(|dimension| value(Mc::ResourceKey(dimension, DIMENSION.to_owned()))).collect())))),
        (Family::Server, "getDefaultGameType" | "getForcedGameType") => |rt, _, _| {
            let mode = rt.host.server_info().game_mode;
            game_type(rt, &mode)
        },
        (Family::Server, "getWorldData" | "getProfileCache" | "getProfileRepository" | "getConnection" | "getRecipeManager" | "getAdvancements" | "getScoreboard" | "getGameRules" | "registryAccess" | "getStructureManager" | "getFunctions" | "getServerResources" | "getResourceManager" | "getPackRepository" | "getCustomBossEvents" | "getStatusJson") => |_, descriptor, _| Ok(value(Mc::MinecraftValue(leak(descriptor.rsplit(')').next().unwrap_or_default().trim_start_matches('L').trim_end_matches(';').to_owned())))),
        (Family::Server, "execute" | "submit" | "executeIfPossible" | "tell") => |rt, _, args| {
            if let Some(task) = args.last().and_then(Value::r) {
                rt.call_functional(&task, "run", "()V", &[])?;
            }
            Ok(Value::Void)
        },
        (Family::PlayerList, "broadcastSystemMessage") => |rt, _, args| {
            let text = text_of(rt, &args[1]);
            rt.host.broadcast(&text);
            Ok(Value::Void)
        },
        (Family::PlayerList, "getPlayers") => |rt, _, _| Ok(jdk::new_list(rt.host.players().into_iter().map(|id| value(Mc::Player(id))).collect())),
        (Family::PlayerList, "getPlayerByName") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            Ok(rt.host.player_by_name(&name).map_or_else(Value::null, |id| value(Mc::Player(id))))
        },
        (Family::PlayerList, "getPlayer") => |rt, _, args| {
            let id = match args.get(1).and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Uuid(id) => Some(*id),
                    _ => None,
                },
                None => None,
            };
            Ok(id.filter(|id| rt.host.players().contains(id)).map_or_else(Value::null, |id| value(Mc::Player(id))))
        },
        (Family::PlayerList, "getPlayerCount") => |rt, _, _| Ok(Value::I(rt.host.players().len() as i32)),
        (Family::PlayerList, "getPlayerNamesArray") => |rt, _, _| {
            let ids = rt.host.players();
            let names = ids.into_iter().map(|id| Some(Obj::string(rt.host.player_name(id).unwrap_or_default()))).collect();
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/String".to_owned(), names)))))
        },
        (Family::Commands, "performPrefixedCommand" | "performCommand") => |rt, _, args| {
            let sender = sender_of(rt, args, 1)?;
            let command = arg_str(args, 2).unwrap_or_default();
            rt.host.run_command(&sender, command.trim_start_matches('/'));
            Ok(Value::Void)
        },
        (Family::Commands, "literal") => |_, _, args| Ok(value(Mc::Builder(CommandNode::literal(&arg_str(args, 0).unwrap_or_default())))),
        (Family::Commands, "argument") => |rt, _, args| {
            let kind = match handle(rt, args, 1)? {
                Mc::ArgumentType(kind) => kind,
                _ => ArgKind::Word,
            };
            let mut node = CommandNode::literal(&arg_str(args, 0).unwrap_or_default());
            node.argument = Some(kind);
            Ok(value(Mc::Builder(node)))
        },
        (Family::Commands, "hasPermission") => |rt, _, args| Ok(value(match handle(rt, args, 0) {
            Ok(Mc::Permission(level)) => Mc::Permission(level),
            _ => Mc::Permission(args[0].i()),
        })),
        (Family::ChatMessage, "signedContent") => |rt, _, args| match this(rt, args)? {
            Mc::ChatMessage(text) => Ok(string(text)),
            _ => Ok(string("")),
        },
        (Family::ChatMessage, "decoratedContent" | "unsignedContent") => |rt, _, args| match this(rt, args)? {
            Mc::ChatMessage(text) => Ok(component(Text::literal(text))),
            _ => Ok(component(Text::default())),
        },

        // ---- command sources and Brigadier ----
        (Family::Source, "sendSuccess") => |rt, _, args| {
            let sender = sender_of(rt, args, 0)?;
            let supplier = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let produced = rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?;
            let text = text_of(rt, &produced);
            rt.host.reply(&sender, &text, false);
            Ok(Value::Void)
        },
        (Family::Source, "sendFailure") => |rt, _, args| {
            let sender = sender_of(rt, args, 0)?;
            let text = text_of(rt, &args[1]);
            rt.host.reply(&sender, &text, true);
            Ok(Value::Void)
        },
        (Family::Source, "sendSystemMessage") => |rt, _, args| {
            let sender = sender_of(rt, args, 0)?;
            let text = text_of(rt, &args[1]);
            rt.host.reply(&sender, &text, false);
            Ok(Value::Void)
        },
        (Family::Source, "getPlayer") => |rt, _, args| Ok(match sender_of(rt, args, 0)? {
            Sender::Player(id) => value(Mc::Player(id)),
            Sender::Console => Value::null(),
        }),
        (Family::Source, "getPlayerOrException" | "getEntityOrException") => |rt, _, args| match sender_of(rt, args, 0)? {
            Sender::Player(id) => Ok(value(Mc::Player(id))),
            Sender::Console => Err(rt.throwable("com/mojang/brigadier/exceptions/CommandSyntaxException", Some("A player is required to run this command here".to_owned()))),
        },
        (Family::Source, "getEntity") => |rt, _, args| Ok(match sender_of(rt, args, 0)? {
            Sender::Player(id) => value(Mc::Player(id)),
            Sender::Console => Value::null(),
        }),
        (Family::Source, "isPlayer") => |rt, _, args| Ok(boolean(matches!(sender_of(rt, args, 0)?, Sender::Player(_)))),
        (Family::Source, "getServer") => |_, _, _| Ok(value(Mc::Server)),
        (Family::Source, "getLevel") => |rt, _, args| Ok(value(Mc::Level(match sender_of(rt, args, 0)? {
            Sender::Player(id) => rt.host.player_position(id).map_or_else(|| "minecraft:overworld".to_owned(), |(_, dimension)| dimension),
            Sender::Console => "minecraft:overworld".to_owned(),
        }))),
        (Family::Source, "getTextName") => |rt, _, args| Ok(string(match sender_of(rt, args, 0)? {
            Sender::Player(id) => rt.host.player_name(id).unwrap_or_default(),
            Sender::Console => "Server".to_owned(),
        })),
        (Family::Source, "getDisplayName") => |rt, _, args| Ok(component(Text::literal(match sender_of(rt, args, 0)? {
            Sender::Player(id) => rt.host.player_name(id).unwrap_or_default(),
            Sender::Console => "Server".to_owned(),
        }))),
        (Family::Source, "getPosition") => |rt, _, args| Ok(value(Mc::Vec3(match sender_of(rt, args, 0)? {
            Sender::Player(id) => rt.host.player_position(id).map_or([0.0; 3], |(position, _)| position),
            Sender::Console => [0.0; 3],
        }))),
        (Family::Source, "permissions" | "hasPermission") => |rt, _, args| {
            let sender = sender_of(rt, args, 0)?;
            let level = rt.host.permission_level(&sender);
            Ok(if args.len() > 1 { boolean(level >= args[1].i()) } else { value(Mc::Permission(level)) })
        },
        (Family::Source, "checkPermission") => |rt, _, args| {
            // `checkPermission(Identifier, PermissionLevel)`: the level decides, as for a server without a permissions mod.
            let sender = sender_of(rt, args, 0)?;
            let level = rt.host.permission_level(&sender);
            let needed = match args.last().and_then(Value::r).and_then(|obj| obj.as_mc()) {
                Some(Mc::Permission(needed)) => needed,
                _ => 0,
            };
            Ok(boolean(level >= needed))
        },
        (Family::Source, "withSuppressedOutput" | "withPermission" | "withMaximumPermission") => |_, _, args| Ok(args[0].clone()),
        (Family::Context, "getSource") => |rt, _, args| match this(rt, args)? {
            Mc::Context { sender, .. } => Ok(value(Mc::Source(sender))),
            _ => Ok(value(Mc::Source(Sender::Console))),
        },
        (Family::Context, "getArgument") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            context_argument(rt, &args[0], &name)
        },
        (Family::Context, "getInput") => |rt, _, args| match this(rt, args)? {
            Mc::Context { input, .. } => Ok(string(&input)),
            _ => Ok(string("")),
        },
        (Family::Context, "getRange") => |rt, _, args| match this(rt, args)? {
            Mc::Context { input, .. } => Ok(value(Mc::Range(0, input.len()))),
            _ => Ok(value(Mc::Range(0, 0))),
        },
        (Family::Context, "getLastChild" | "copyFor") => |_, _, args| Ok(args[0].clone()),
        (Family::Context, "getChild" | "getRedirectModifier") => |_, _, _| Ok(Value::null()),
        (Family::Context, "getNodes") => |rt, _, args| match this(rt, args)? {
            Mc::Context { nodes, .. } => Ok(jdk::new_list(nodes.into_iter().map(|(name, start, end)| value(Mc::ParsedNode(name, start, end))).collect())),
            _ => Ok(jdk::new_list(Vec::new())),
        },
        (Family::Context, "isForked") => |_, _, _| Ok(boolean(false)),
        (Family::Context, "hasNodes") => |_, _, _| Ok(boolean(true)),
        (Family::Brigadier, "literal") => |_, _, args| Ok(value(Mc::Builder(CommandNode::literal(&arg_str(args, 0).unwrap_or_default())))),
        (Family::Brigadier, "argument") => |rt, _, args| {
            let kind = match handle(rt, args, 1)? {
                Mc::ArgumentType(kind) => kind,
                _ => ArgKind::Word,
            };
            let mut node = CommandNode::literal(&arg_str(args, 0).unwrap_or_default());
            node.argument = Some(kind);
            Ok(value(Mc::Builder(node)))
        },
        (Family::Brigadier, "then") => |rt, _, args| {
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let child = match handle(rt, args, 1)? {
                Mc::Builder(node) => node,
                _ => return Err(rt.unsupported("then() with a built command node")),
            };
            if let Kind::Mc(Mc::Builder(node)) = &mut *target.borrow_mut() {
                node.add_child(child);
            }
            Ok(args[0].clone())
        },
        (Family::Brigadier, "executes") => |rt, _, args| {
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let command = args[1].r();
            if let Kind::Mc(Mc::Builder(node)) = &mut *target.borrow_mut() {
                node.executes = command;
            }
            Ok(args[0].clone())
        },
        (Family::Brigadier, "requires") => |rt, _, args| {
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let requirement = match args[1].r() {
                Some(obj) => match obj.as_mc() {
                    Some(Mc::Permission(level)) => Some(Requirement::Level(level)),
                    _ => Some(Requirement::Predicate(obj)),
                },
                None => None,
            };
            if let Kind::Mc(Mc::Builder(node)) = &mut *target.borrow_mut() {
                node.requires = requirement;
            }
            Ok(args[0].clone())
        },
        (Family::Brigadier, "redirect" | "fork" | "forward") => |rt, _, args| {
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let to = match handle(rt, args, 1) {
                Ok(Mc::CommandNodeHandle(name)) => Some(name),
                Ok(Mc::Builder(node)) => Some(node.name),
                _ => None,
            };
            if let Kind::Mc(Mc::Builder(node)) = &mut *target.borrow_mut() {
                node.redirect = to;
            }
            Ok(args[0].clone())
        },
        (Family::Brigadier, "suggests") => |_, _, args| Ok(args[0].clone()),
        // A built node keeps its whole tree, so it can be added under another node or the root later.
        (Family::Brigadier, "build") => |rt, _, args| match this(rt, args)? {
            Mc::Builder(node) => Ok(value(Mc::Builder(node))),
            _ => Ok(Value::null()),
        },
        (Family::Brigadier, "addChild") => |rt, _, args| {
            let child = match handle(rt, args, 1)? {
                Mc::Builder(node) => node,
                Mc::CommandNodeHandle(name) => match rt.state.commands.iter().find(|(_, node)| node.name == name) {
                    Some((_, node)) => node.clone(),
                    None => return Ok(Value::Void),
                },
                _ => return Err(rt.unsupported("adding this kind of command node")),
            };
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let parent = match &*target.borrow() {
                Kind::Mc(Mc::CommandNodeHandle(name)) => Some(name.clone()),
                _ => None,
            };
            match parent {
                // The dispatcher's root: a new top-level command.
                Some(root) if root.is_empty() => register_node(rt, child),
                Some(name) => {
                    if let Some((_, existing)) = rt.state.commands.iter_mut().find(|(_, node)| node.name == name) {
                        existing.add_child(child);
                    }
                }
                None => {
                    if let Kind::Mc(Mc::Builder(node)) = &mut *target.borrow_mut() {
                        node.add_child(child);
                    }
                }
            }
            Ok(Value::Void)
        },
        (Family::Brigadier, "register") => |rt, _, args| {
            let node = match handle(rt, args, 1)? {
                Mc::Builder(node) => node,
                _ => return Err(rt.unsupported("registering a built command node")),
            };
            let name = node.name.clone();
            register_node(rt, node);
            Ok(value(Mc::CommandNodeHandle(name)))
        },
        (Family::Brigadier, "getRoot") => |_, _, _| Ok(value(Mc::CommandNodeHandle(String::new()))),
        // Queries on a registered node: its name, command, children and requirement.
        (Family::Brigadier, "getName" | "getLiteral" | "getUsageText") => |rt, _, args| match this(rt, args)? {
            Mc::CommandNodeHandle(name) => Ok(string(name)),
            Mc::Builder(node) => Ok(string(node.name)),
            _ => Ok(string("")),
        },
        (Family::Brigadier, "getCommand") => |rt, _, args| {
            let node = match this(rt, args)? {
                Mc::CommandNodeHandle(name) => rt.state.commands.iter().find(|(_, node)| node.name == name).map(|(_, node)| node.clone()),
                Mc::Builder(node) => Some(node),
                _ => None,
            };
            Ok(node.and_then(|node| node.executes).map_or_else(Value::null, Value::of))
        },
        (Family::Brigadier, "getChildren") => |rt, _, args| {
            let children: Vec<Value> = match this(rt, args)? {
                Mc::CommandNodeHandle(name) if name.is_empty() => rt.state.commands.iter().map(|(_, node)| value(Mc::CommandNodeHandle(node.name.clone()))).collect(),
                Mc::CommandNodeHandle(name) => rt.state.commands.iter().find(|(_, node)| node.name == name).map(|(_, node)| node.children.iter().map(|child| value(Mc::Builder(child.clone()))).collect()).unwrap_or_default(),
                Mc::Builder(node) => node.children.into_iter().map(|child| value(Mc::Builder(child))).collect(),
                _ => Vec::new(),
            };
            Ok(jdk::new_list(children))
        },
        (Family::Brigadier, "getChild") => |rt, _, args| {
            let wanted = arg_str(args, 1).unwrap_or_default();
            Ok(match this(rt, args)? {
                Mc::CommandNodeHandle(name) if name.is_empty() => rt.state.commands.iter().find(|(_, node)| node.name == wanted).map_or_else(Value::null, |(_, node)| value(Mc::CommandNodeHandle(node.name.clone()))),
                Mc::CommandNodeHandle(name) => rt.state.commands.iter().find(|(_, node)| node.name == name).and_then(|(_, node)| node.children.iter().find(|child| child.name == wanted).cloned()).map_or_else(Value::null, |child| value(Mc::Builder(child))),
                Mc::Builder(node) => node.children.into_iter().find(|child| child.name == wanted).map_or_else(Value::null, |child| value(Mc::Builder(child))),
                _ => Value::null(),
            })
        },
        (Family::Brigadier, "getRedirect") => |_, _, _| Ok(Value::null()),
        (Family::Brigadier, "isFork") => |_, _, _| Ok(boolean(false)),
        (Family::ArgumentType, _) => return argument_method(owner, name),

        // ---- events ----
        (Family::FabricEvent, "register") => |rt, _, args| {
            let key = match this(rt, args)? {
                Mc::Event(key) => key,
                _ => return Err(rt.unsupported("an unknown event")),
            };
            let callback = args.last().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            rt.listen(&key, Handler::Callback(callback));
            Ok(Value::Void)
        },
        (Family::FabricEvent, "invoker") => |rt, _, args| {
            let key = match this(rt, args)? {
                Mc::Event(key) => key,
                _ => return Err(rt.null_pointer()),
            };
            let Some(factory) = rt.state.event_factories.get(&key).cloned() else {
                return Err(rt.unsupported("invoking a built-in Fabric event from a mod"));
            };
            // Fabric builds the invoker from the listeners array with the factory the mod gave EventFactory.
            let listeners: Vec<crate::value::Ref> = rt.state.listeners.get(&key).map(|listeners| listeners.iter().filter_map(|listener| match &listener.handler {
                Handler::Callback(obj) => Some(Some(obj.clone())),
                Handler::Method { .. } => None,
            }).collect()).unwrap_or_default();
            let array = Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), listeners))));
            rt.call_functional(&factory, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[array])
        },
        (Family::FabricEvent, "addPhaseOrdering") => |_, _, _| Ok(Value::Void),
        (Family::EventBus, "addListener") => |rt, _, args| {
            let callback = args.last().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            let explicit = args[1..args.len() - 1].iter().find_map(|arg| match arg.r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(name) => Some(name.clone()),
                    _ => None,
                },
                None => None,
            });
            let event = explicit.or_else(|| listener_event_class(&callback)).unwrap_or_default();
            rt.listen(&neoforge_event_key(&event), Handler::Callback(callback));
            Ok(Value::Void)
        },
        (Family::EventBus, "register") => |rt, _, args| {
            let target = args[1].r().ok_or_else(|| rt.null_pointer())?;
            rt.register_subscriber(&target);
            Ok(Value::Void)
        },
        (Family::EventBus, "post") => |rt, _, _| Err(rt.unsupported("posting events from a mod")),
        (Family::GameEvent, _) => return game_event_method(name),

        // ---- mixin callbacks ----
        (Family::Callback, _) => return crate::mixin::callback_method(name),
        (Family::Operation, "call") => |rt, _, args| crate::mixin::call_operation(rt, args),
        _ => return loader_method(owner, name),
    };
    Some(native)
}

fn loader_method(owner: &str, name: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        // A fresh seed for `RandomSource.create()` and friends: vanilla mixes a counter with the clock.
        ("net/minecraft/world/level/levelgen/RandomSupport", "generateUniqueSeed") => |rt, _, _| Ok(Value::J((rt.next_random() * 9_007_199_254_740_992.0) as i64 ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos() as i64))),
        ("net/fabricmc/loader/api/FabricLoader", "getInstance") => |_, _, _| Ok(value(Mc::MinecraftValue("FabricLoader"))),
        ("net/fabricmc/loader/api/FabricLoader", "isModLoaded") => |rt, _, args| {
            let id = arg_str(args, 1).unwrap_or_default();
            Ok(boolean(rt.state.mods.iter().any(|def| def.id == id) || matches!(id.as_str(), "minecraft" | "fabricloader" | "fabric-api" | "java")))
        },
        ("net/fabricmc/loader/api/FabricLoader", "getEnvironmentType") => |rt, _, _| rt.get_static("net/fabricmc/api/EnvType", "SERVER", "Lnet/fabricmc/api/EnvType;"),
        ("net/fabricmc/loader/api/FabricLoader", "getModContainer") => |rt, _, args| {
            let id = arg_str(args, 1).unwrap_or_default();
            let found = rt.state.mods.iter().find(|def| def.id == id).map(|def| def.id);
            Ok(Value::of(Obj::new(Kind::Optional(found.map(|id| Obj::mc(Mc::ModContainer(id)))))))
        },
        ("net/fabricmc/loader/api/FabricLoader", "getAllMods") => |rt, _, _| {
            let mods: Vec<Value> = rt.state.mods.iter().filter(|def| !def.id.starts_with("library:")).map(|def| value(Mc::ModContainer(def.id))).collect();
            Ok(jdk::new_list(mods))
        },
        ("net/fabricmc/loader/api/FabricLoader", "getConfigDir") => |_, _, _| {
            // Fabric makes the directory before mods start.
            let _ = std::fs::create_dir_all("config");
            Ok(crate::io::path_value(std::path::PathBuf::from("config")))
        },
        ("net/fabricmc/loader/api/FabricLoader", "getGameDir") => |_, _, _| Ok(crate::io::path_value(std::path::PathBuf::from("."))),
        ("net/fabricmc/loader/api/FabricLoader", "getEntrypoints" | "getEntrypointContainers") => |_, _, _| Ok(jdk::new_list(Vec::new())),
        ("net/fabricmc/loader/api/FabricLoader", "getObjectShare") => |_, _, _| Ok(Value::of(Obj::new(Kind::Map(crate::value::JMap::new())))),
        ("net/fabricmc/loader/api/ModContainer", "getMetadata") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => Ok(value(Mc::ModMetadata(id))),
            _ => Err(rt.null_pointer()),
        },
        ("net/fabricmc/loader/api/ModContainer", "getRootPaths") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => Ok(jdk::new_list(vec![crate::io::resource_value(id, "")])),
            _ => Ok(jdk::new_list(Vec::new())),
        },
        ("net/fabricmc/loader/api/ModContainer", "getRootPath") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => Ok(crate::io::resource_value(id, "")),
            _ => Err(rt.null_pointer()),
        },
        ("net/fabricmc/loader/api/ModContainer", "getPath") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => Ok(crate::io::resource_value(id, &arg_str(args, 1).unwrap_or_default())),
            _ => Err(rt.null_pointer()),
        },
        ("net/fabricmc/loader/api/ModContainer", "findPath") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => {
                let path = arg_str(args, 1).unwrap_or_default();
                let path = path.trim_start_matches('/');
                let def = rt.state.mods.iter().find(|def| def.id == id);
                let present = def.is_some_and(|def| def.resource(path).is_some() || def.resources.iter().any(|(name, _)| name.starts_with(&format!("{path}/"))));
                Ok(Value::of(Obj::new(Kind::Optional(present.then(|| crate::io::resource_value(id, path).r()).flatten()))))
            }
            _ => Ok(Value::of(Obj::new(Kind::Optional(None)))),
        },
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getId") => |rt, _, args| match this(rt, args)? {
            Mc::ModMetadata(id) => Ok(string(id)),
            _ => Ok(string("")),
        },
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getName") => |rt, _, args| match this(rt, args)? {
            Mc::ModMetadata(id) => Ok(string(rt.state.mods.iter().find(|def| def.id == id).map_or(id, |def| def.name))),
            _ => Ok(string("")),
        },
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getVersion") => |rt, _, args| match this(rt, args)? {
            Mc::ModMetadata(id) => Ok(value(Mc::Version(rt.state.mods.iter().find(|def| def.id == id).map_or("", |def| def.version).to_owned()))),
            _ => Ok(value(Mc::Version(String::new()))),
        },
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getDescription") => |_, _, _| Ok(string("")),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getAuthors" | "getContributors" | "getDependencies") => |_, _, _| Ok(jdk::new_list(Vec::new())),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getCustomValue") => |_, _, _| Ok(Value::null()),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "containsCustomValue") => |_, _, _| Ok(boolean(false)),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getContact") => |_, _, _| Ok(value(Mc::MinecraftValue("ContactInformation"))),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getLicense" | "getProvides") => |_, _, _| Ok(jdk::new_list(Vec::new())),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getType") => |_, _, _| Ok(string("fabric")),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getEnvironment") => |rt, _, _| rt.get_static("net/fabricmc/loader/api/metadata/ModEnvironment", "UNIVERSAL", "Lnet/fabricmc/loader/api/metadata/ModEnvironment;"),
        ("net/fabricmc/loader/api/metadata/ModMetadata", "getIconPath") => |_, _, _| Ok(Value::of(Obj::new(Kind::Optional(None)))),
        ("net/fabricmc/loader/api/metadata/ContactInformation", "get") => |_, _, _| Ok(Value::of(Obj::new(Kind::Optional(None)))),
        ("net/fabricmc/loader/api/metadata/ContactInformation", "asMap") => |_, _, _| Ok(Value::of(Obj::new(Kind::Map(crate::value::JMap::new())))),
        ("net/minecraft/server/MinecraftServer", "invalidateStatus") => |_, _, _| Ok(Value::Void),
        ("net/minecraft/util/Util", "toMutableList") => |_, _, _| Ok(Value::of(Obj::new(Kind::Collector(crate::streams::Collect::List)))),
        ("net/minecraft/util/Util", "getEpochMillis") => |_, _, _| Ok(Value::J(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64))),
        ("net/minecraft/util/Util", "getNanos") => |_, _, _| Ok(Value::J(monotonic().as_nanos() as i64)),
        ("net/minecraft/util/Util", "getMillis") => |_, _, _| Ok(Value::J(monotonic().as_millis() as i64)),
        ("net/minecraft/util/Util", "make") => |rt, descriptor, args| {
            if descriptor.starts_with("(Ljava/util/function/Supplier;)") {
                let supplier = args[0].r().ok_or_else(|| rt.null_pointer())?;
                return rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[]);
            }
            let consumer = args[1].r().ok_or_else(|| rt.null_pointer())?;
            rt.call_functional(&consumer, "accept", "(Ljava/lang/Object;)V", &[args[0].clone()])?;
            Ok(args[0].clone())
        },
        ("net/minecraft/server/permissions/PermissionSet" | "net/minecraft/server/permissions/LevelBasedPermissionSet" | "net/minecraft/server/permissions/PermissionCheck", "hasPermission" | "check") => |rt, _, args| {
            let level = match this(rt, args)? {
                Mc::Permission(level) => level,
                _ => 0,
            };
            let needed = match args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()) {
                Some(Mc::Permission(needed)) => needed,
                _ => 0,
            };
            Ok(boolean(level >= needed))
        },
        ("net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/Level", "getWorldBorder") => |rt, _, args| match this(rt, args)? {
            Mc::Level(dimension) => Ok(value(Mc::WorldBorder(dimension))),
            _ => Ok(value(Mc::WorldBorder("minecraft:overworld".to_owned()))),
        },
        ("net/minecraft/world/level/border/WorldBorder", _) => return world_border_method(name),
        ("net/fabricmc/fabric/api/util/TriState", "of") => |rt, _, args| tri_state(rt, Some(args[0].z())),
        ("net/fabricmc/fabric/api/util/TriState", "ofNullable") => |rt, _, args| {
            let flag = args[0].r().and_then(|obj| obj.unboxed()).map(|value| value.z());
            tri_state(rt, flag)
        },
        ("net/fabricmc/fabric/api/util/TriState", "get") => |rt, _, args| Ok(boolean(tri_of(rt, args)? == Some(true))),
        ("net/fabricmc/fabric/api/util/TriState", "getBoxed") => |rt, _, args| Ok(tri_of(rt, args)?.map_or_else(Value::null, |flag| Value::of(Obj::new(Kind::Boxed(crate::value::Boxed::Bool(flag)))))),
        ("net/fabricmc/fabric/api/util/TriState", "orElse") => |rt, _, args| Ok(boolean(tri_of(rt, args)?.unwrap_or(args[1].z()))),
        ("net/fabricmc/fabric/api/util/TriState", "orElseGet") => |rt, _, args| match tri_of(rt, args)? {
            Some(flag) => Ok(boolean(flag)),
            None => {
                let supplier = args[1].r().ok_or_else(|| rt.null_pointer())?;
                rt.call_functional(&supplier, "getAsBoolean", "()Z", &[])
            }
        },
        ("java/lang/ThreadGroup", _) => |_, descriptor, _| Ok(if descriptor.ends_with(")V") { Value::Void } else if descriptor.ends_with(")Z") { boolean(false) } else if descriptor.ends_with(")I") { Value::I(0) } else { Value::null() }),
        ("org/slf4j/MarkerFactory", "getMarker" | "getDetachedMarker") => |_, _, args| Ok(value(Mc::Marker(args[0].r().and_then(|obj| obj.as_str()).unwrap_or_default()))),
        ("net/minecraft/server/permissions/PermissionLevel", "id") => |rt, _, args| match this(rt, args)? {
            Mc::Permission(level) => Ok(Value::I(level)),
            _ => Ok(Value::I(0)),
        },
        ("net/minecraft/server/permissions/PermissionLevel", "byId") => |_, _, args| Ok(value(Mc::Permission(args[0].i().clamp(0, 4)))),
        ("net/minecraft/util/GsonHelper", "parse" | "parseArray") => |rt, descriptor, args| {
            // Strict-enough JSON parsing through the converted Gson, as the game's helper does.
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let is_stream = matches!(&*obj.borrow(), Kind::Reader { .. } | Kind::InBytes { .. } | Kind::Instance { .. });
            let text = if is_stream { crate::bytes::take_text(rt, &args[0])? } else { jdk::text_of(rt, &obj) };
            let element = rt.invoke(crate::Call::Static, "com/google/gson/JsonParser", "parseString", "(Ljava/lang/String;)Lcom/google/gson/JsonElement;", &[string(text)])?;
            let getter = if descriptor.ends_with("JsonArray;") { "getAsJsonArray" } else { "getAsJsonObject" };
            let returned = if getter == "getAsJsonArray" { "()Lcom/google/gson/JsonArray;" } else { "()Lcom/google/gson/JsonObject;" };
            rt.invoke(crate::Call::Virtual, "com/google/gson/JsonElement", getter, returned, &[element])
        },
        ("java/nio/charset/CodingErrorAction", _) => |_, _, _| Ok(Value::Void),
        ("java/nio/charset/CharsetDecoder" | "java/nio/charset/CharsetEncoder", "onMalformedInput" | "onUnmappableCharacter" | "reset" | "replaceWith") => |_, _, args| Ok(args[0].clone()),
        // Fabric's biome modification API changes world generation, which Calcite does not let mods change: the
        // modifications are accepted and have no effect.
        ("net/fabricmc/fabric/api/biome/v1/BiomeModifications", "create") => |rt, _, args| {
            let id = args.first().and_then(Value::r).map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            let name = rt.state.mods.get(rt.state.current).map_or("?", |def| def.id);
            rt.host.log(LogLevel::Warn, name, &format!("biome modification {id} is not applied: Calcite does not let mods change world generation"));
            Ok(value(Mc::MinecraftValue("BiomeModification")))
        },
        ("net/fabricmc/fabric/api/biome/v1/BiomeModifications", _) => |_, _, _| Ok(Value::Void),
        ("net/fabricmc/fabric/api/biome/v1/BiomeModification", _) => |_, _, args| Ok(args[0].clone()),
        ("net/fabricmc/fabric/api/biome/v1/BiomeSelectors", _) => |_, _, _| Ok(value(Mc::MinecraftValue("BiomeSelector"))),
        // SavedData: a mod's world data. Dirtiness is tracked on the object; the data lives as long as the server.
        ("net/minecraft/world/level/saveddata/SavedData", "setDirty") => |rt, descriptor, args| {
            let dirty = if descriptor == "(Z)V" { args[1].z() } else { true };
            rt.put_field("net/minecraft/world/level/saveddata/SavedData", "\0dirty", &args[0].r(), boolean(dirty))?;
            Ok(Value::Void)
        },
        ("net/minecraft/world/level/saveddata/SavedData", "isDirty") => |rt, _, args| rt.get_field("net/minecraft/world/level/saveddata/SavedData", "\0dirty", "Z", &args[0].r()),
        ("net/minecraft/world/level/saveddata/SavedData", "<init>") => |_, _, _| Ok(Value::Void),
        ("net/minecraft/world/level/saveddata/SavedDataType", "<init>") => |rt, _, args| {
            // SavedDataType(id, constructor, codec, fixType): what computeIfAbsent needs is the id and constructor.
            let id = args.get(1).and_then(Value::r).map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            let constructor = args.get(2).and_then(Value::r);
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::SavedDataType(id, constructor)));
            }
            Ok(Value::Void)
        },
        ("net/minecraft/server/level/ServerLevel", "getDataStorage") | ("net/minecraft/server/MinecraftServer", "getDataStorage") => |_, _, _| Ok(value(Mc::MinecraftValue("DimensionDataStorage"))),
        ("net/minecraft/world/level/storage/DimensionDataStorage", "computeIfAbsent" | "get") => |rt, descriptor, args| {
            let (id, constructor) = match handle(rt, args, 1)? {
                Mc::SavedDataType(id, constructor) => (id, constructor),
                _ => return Err(rt.unsupported("this kind of saved data")),
            };
            let key = ("saved-data".to_owned(), id);
            if let Some(found) = rt.state.attachments.get(&key) {
                return Ok(found.clone());
            }
            if descriptor.contains(")Ljava/util/Optional;") {
                return Ok(Value::null());
            }
            let constructor = constructor.ok_or_else(|| rt.null_pointer())?;
            let made = rt.call_functional(&constructor, "get", "()Ljava/lang/Object;", &[])?;
            rt.state.attachments.insert(key, made.clone());
            Ok(made)
        },
        ("net/minecraft/world/level/storage/DimensionDataStorage", "set" | "setDirty" | "save" | "scheduleSave") => |_, _, _| Ok(Value::Void),
        // Fabric's data attachments: values a mod hangs on players, entities, chunks or worlds.
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry", "create" | "createDefaulted" | "createPersistent") => |rt, descriptor, args| {
            let id = args[0].r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            let initializer = if descriptor.contains("Ljava/util/function/Supplier;") { args.get(1).and_then(Value::r) } else { None };
            Ok(value(Mc::Attachment(id, initializer)))
        },
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry", "builder") => |_, _, _| Ok(value(Mc::Attachment(String::new(), None))),
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder", "initializer") => |rt, _, args| match this(rt, args)? {
            Mc::Attachment(id, _) => Ok(value(Mc::Attachment(id, args[1].r()))),
            _ => Ok(args[0].clone()),
        },
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder", "buildAndRegister") => |rt, _, args| match this(rt, args)? {
            Mc::Attachment(_, initializer) => Ok(value(Mc::Attachment(args[1].r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default(), initializer))),
            _ => Ok(args[0].clone()),
        },
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder", _) => |_, _, args| Ok(args[0].clone()),
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentType", "identifier") => |rt, _, args| match this(rt, args)? {
            Mc::Attachment(id, _) => Ok(value(Mc::Identifier(id))),
            _ => Ok(Value::null()),
        },
        ("net/fabricmc/fabric/api/attachment/v1/AttachmentType", "isPersistent") => |_, _, _| Ok(boolean(false)),
        (owner, "getAttached") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::Get),
        (owner, "getAttachedOrThrow") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::GetOrThrow),
        (owner, "getAttachedOrCreate") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::GetOrCreate),
        (owner, "getAttachedOrElse") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::GetOrElse),
        (owner, "getAttachedOrSet") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::GetOrSet),
        (owner, "getAttachedOrGet") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::GetOrGet),
        (owner, "hasAttached") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::Has),
        (owner, "setAttached") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::Set),
        (owner, "removeAttached") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::Remove),
        (owner, "modifyAttached") if is_attachment_target(owner) => |rt, _, args| attachment_call(rt, args, Attach::Modify),
        ("net/minecraft/resources/ResourceKey", "codec" | "streamCodec") => |_, _, _| Ok(value(Mc::Codec("ResourceKey.codec"))),
        // Calcite manages sleeping itself; a mod's request to recount sleepers has nothing to add.
        ("net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player", "getAbilities") => |rt, _, args| Ok(value(Mc::Abilities(player_of(rt, args, 0)?))),
        ("net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player", "onUpdateAbilities") => |rt, _, args| {
            // Field writes already reached the player; this resends them, as the game does.
            let id = player_of(rt, args, 0)?;
            if let Some(abilities) = rt.host.player_abilities(id) {
                rt.host.set_player_abilities(id, abilities);
            }
            Ok(Value::Void)
        },
        // ---- parsed command nodes and ranges ----
        ("com/mojang/brigadier/context/ParsedCommandNode", "getRange") => |rt, _, args| match this(rt, args)? {
            Mc::ParsedNode(_, start, end) => Ok(value(Mc::Range(start, end))),
            _ => Ok(value(Mc::Range(0, 0))),
        },
        ("com/mojang/brigadier/context/ParsedCommandNode", "toString") => |rt, _, args| match this(rt, args)? {
            Mc::ParsedNode(name, start, end) => Ok(string(format!("{name}@StringRange{{start={start}, end={end}}}"))),
            _ => Ok(string("")),
        },
        ("com/mojang/brigadier/context/StringRange", "getStart") => |rt, _, args| match this(rt, args)? {
            Mc::Range(start, _) => Ok(Value::I(start as i32)),
            _ => Ok(Value::I(0)),
        },
        ("com/mojang/brigadier/context/StringRange", "getEnd") => |rt, _, args| match this(rt, args)? {
            Mc::Range(_, end) => Ok(Value::I(end as i32)),
            _ => Ok(Value::I(0)),
        },
        ("com/mojang/brigadier/context/StringRange", "getLength") => |rt, _, args| match this(rt, args)? {
            Mc::Range(start, end) => Ok(Value::I((end - start) as i32)),
            _ => Ok(Value::I(0)),
        },
        ("com/mojang/brigadier/context/StringRange", "isEmpty") => |rt, _, args| Ok(boolean(matches!(this(rt, args)?, Mc::Range(start, end) if start == end))),
        ("com/mojang/brigadier/context/StringRange", "at") => |_, _, args| Ok(value(Mc::Range(args[0].i().max(0) as usize, args[0].i().max(0) as usize))),
        ("com/mojang/brigadier/context/StringRange", "between") => |_, _, args| Ok(value(Mc::Range(args[0].i().max(0) as usize, args[1].i().max(0) as usize))),
        ("com/mojang/brigadier/context/StringRange", "get") => |rt, _, args| {
            let Mc::Range(start, end) = this(rt, args)? else { return Ok(string("")) };
            let text = args[1].r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            Ok(string(text.get(start..end.min(text.len())).unwrap_or_default()))
        },
        // ---- the game's bootstrap: Calcite has run it by the time converted code asks ----
        ("net/minecraft/server/Bootstrap", "checkBootstrapCalled" | "validate") => |_, _, _| Ok(Value::Void),
        // A program that bootstraps the game itself (Calcite's data extractors) gets frozen registries, as it would.
        ("net/minecraft/server/Bootstrap", "bootStrap") => |rt, _, _| {
            for error in rt.freeze_registries() {
                eprintln!("{error}");
            }
            Ok(Value::Void)
        },
        // Fabric's particle type factories, over the converted game's particle types. A complex type keeps its codecs
        // (or the functions that make them from the type) in fields of its own, which `codec`/`streamCodec` read.
        ("net/fabricmc/fabric/api/particle/v1/FabricParticleTypes", "simple") => |rt, descriptor, args| {
            let always_show = if descriptor.starts_with("(Z") { args[0].clone() } else { Value::I(0) };
            Ok(Value::of(rt.new_instance("net/minecraft/core/particles/SimpleParticleType", "(Z)V", &[always_show])?))
        },
        ("net/fabricmc/fabric/api/particle/v1/FabricParticleTypes", "complex") => |rt, descriptor, args| {
            let (always_show, rest) = if descriptor.starts_with("(Z") { (args[0].clone(), &args[1..]) } else { (Value::I(0), args) };
            let made = Value::of(rt.new_instance("net/minecraft/core/particles/ParticleType", "(Z)V", &[always_show])?);
            let target = made.r();
            rt.put_field("net/minecraft/core/particles/ParticleType", "$calcite$codec", &target, rest[0].clone())?;
            rt.put_field("net/minecraft/core/particles/ParticleType", "$calcite$streamCodec", &target, rest[1].clone())?;
            Ok(made)
        },
        ("net/minecraft/core/particles/ParticleType", "codec" | "streamCodec") => |rt, descriptor, args| {
            let field = if descriptor.contains("StreamCodec") { "$calcite$streamCodec" } else { "$calcite$codec" };
            let held = rt.get_field("net/minecraft/core/particles/ParticleType", field, "Ljava/lang/Object;", &args[0].r())?;
            // A function of the type, in the Function-taking forms.
            match held.r() {
                Some(obj) if matches!(&*obj.borrow(), Kind::Lambda(lambda) if lambda.interface == "java/util/function/Function") => rt.call_functional(&obj, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[args[0].clone()]),
                _ => Ok(held),
            }
        },
        // Fabric's block entity type builder, over the converted game's BlockEntityType: the builder holds the factory,
        // then the blocks.
        ("net/fabricmc/fabric/api/object/builder/v1/block/entity/FabricBlockEntityTypeBuilder", "create") => |rt, _, args| {
            let mut held = vec![args[0].clone()];
            held.extend(crate::inherit::elements(rt, &args[1])?);
            Ok(jdk::new_list(held))
        },
        ("net/fabricmc/fabric/api/object/builder/v1/block/entity/FabricBlockEntityTypeBuilder", "addBlock" | "addBlocks") => |rt, descriptor, args| {
            let more = if descriptor.starts_with("([") || descriptor.starts_with("(Ljava/util/Collection;") { crate::inherit::elements(rt, &args[1])? } else { vec![args[1].clone()] };
            if let Some(obj) = args[0].r()
                && let Kind::List(items) = &mut *obj.borrow_mut()
            {
                items.extend(more);
            }
            Ok(args[0].clone())
        },
        ("net/fabricmc/fabric/api/object/builder/v1/block/entity/FabricBlockEntityTypeBuilder", "build") => |rt, _, args| {
            let held = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::List(items) => items.clone(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let (factory, blocks) = held.split_first().ok_or_else(|| rt.null_pointer())?;
            let blocks = Value::of(Obj::new(Kind::Set(blocks.to_vec())));
            Ok(Value::of(rt.new_instance("net/minecraft/world/level/block/entity/BlockEntityType", "(Lnet/minecraft/world/level/block/entity/BlockEntityType$BlockEntitySupplier;Ljava/util/Set;)V", &[factory.clone(), blocks])?))
        },
        // Fabric's interface injection into BlockEntityType (FabricBlockEntityType): more blocks for a type.
        ("net/minecraft/world/level/block/entity/BlockEntityType", "addValidBlock") => |rt, _, args| {
            let blocks = rt.get_field("net/minecraft/world/level/block/entity/BlockEntityType", "validBlocks", "Ljava/util/Set;", &args[0].r())?;
            let known = blocks.r().is_some_and(|obj| matches!(&*obj.borrow(), Kind::Set(items) if items.iter().any(|item| matches!((item.r(), args[1].r()), (Some(left), Some(right)) if left.same(&right)))));
            if !known {
                rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[blocks, args[1].clone()])?;
            }
            Ok(Value::Void)
        },
        // Fabric's interface injection into Registry (FabricRegistry): an old id that now means another. Kept on the
        // registry, for loading worlds saved under the old id.
        ("net/minecraft/core/Registry" | "net/minecraft/core/DefaultedRegistry" | "net/minecraft/core/WritableRegistry" | "net/minecraft/core/MappedRegistry" | "net/minecraft/core/DefaultedMappedRegistry", "addAlias") => |rt, _, args| {
            let target = args[0].r();
            let aliases = rt.get_field("net/minecraft/core/MappedRegistry", "$calcite$aliases", "Ljava/util/Map;", &target)?;
            let aliases = match aliases.r() {
                Some(_) => aliases,
                None => {
                    let made = Value::of(Obj::new(Kind::Map(crate::value::JMap::new())));
                    rt.put_field("net/minecraft/core/MappedRegistry", "$calcite$aliases", &target, made.clone())?;
                    made
                }
            };
            rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[aliases, args[1].clone(), args[2].clone()])?;
            Ok(Value::Void)
        },
        ("net/fabricmc/fabric/api/creativetab/v1/FabricCreativeModeTab", "builder") => |rt, _, _| {
            Ok(Value::of(rt.new_instance("net/minecraft/world/item/CreativeModeTab$Builder", "(Lnet/minecraft/world/item/CreativeModeTab$Row;I)V", &[Value::null(), Value::I(-1)])?))
        },
        // Registrations that only matter to the client or to systems Calcite does not have yet: accepted.
        ("net/fabricmc/fabric/api/recipe/v1/sync/RecipeSynchronization", "synchronizeRecipeSerializer")
        | ("net/fabricmc/fabric/api/recipe/v1/ingredient/CustomIngredientSerializer", "register")
        | ("net/fabricmc/fabric/api/lookup/v1/block/BlockApiLookup", "registerForBlockEntity" | "registerForBlockEntities" | "registerForBlocks" | "registerSelf" | "registerFallback")
        | ("net/fabricmc/fabric/api/item/v1/BlockTransformerHelper", _) => |_, _, _| Ok(Value::Void),
        // Left out of the converted Util (VANILLA_REPLACED_METHODS in calcite-modport): no schema check.
        ("net/minecraft/util/Util", "fetchChoiceType") => |_, _, _| Ok(Value::null()),
        ("net/minecraft/server/Bootstrap", "isBootstrapped") => |_, _, _| Ok(boolean(true)),
        // ---- food ----
        ("net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player", "getFoodData") => |rt, _, args| Ok(value(Mc::Food(player_of(rt, args, 0)?))),
        ("net/minecraft/world/food/FoodData", "getFoodLevel") => |rt, _, args| match this(rt, args)? {
            Mc::Food(id) => Ok(Value::I(rt.host.player_food(id).map_or(20, |food| food.0))),
            _ => Ok(Value::I(20)),
        },
        ("net/minecraft/world/food/FoodData", "getSaturationLevel") => |rt, _, args| match this(rt, args)? {
            Mc::Food(id) => Ok(Value::F(rt.host.player_food(id).map_or(5.0, |food| food.1))),
            _ => Ok(Value::F(5.0)),
        },
        ("net/minecraft/world/food/FoodData", "getExhaustionLevel") => |rt, _, args| match this(rt, args)? {
            Mc::Food(id) => Ok(Value::F(rt.host.player_food(id).map_or(0.0, |food| food.2))),
            _ => Ok(Value::F(0.0)),
        },
        ("net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player" | "net/minecraft/world/entity/LivingEntity", "setHealth") => |rt, _, args| {
            let player = player_of(rt, args, 0)?;
            rt.host.set_player_health(player, args[1].f());
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "setFoodLevel") => |rt, _, args| {
            if let Mc::Food(id) = this(rt, args)? {
                rt.host.set_player_food(id, Some(args[1].i()), None, None);
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "setSaturation") => |rt, _, args| {
            if let Mc::Food(id) = this(rt, args)? {
                rt.host.set_player_food(id, None, Some(args[1].f()), None);
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "setExhaustion") => |rt, _, args| {
            if let Mc::Food(id) = this(rt, args)? {
                rt.host.set_player_food(id, None, None, Some(args[1].f()));
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "addExhaustion") => |rt, _, args| {
            if let Mc::Food(id) = this(rt, args)?
                && let Some((_, _, exhaustion)) = rt.host.player_food(id)
            {
                rt.host.set_player_food(id, None, None, Some(exhaustion + args[1].f()));
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "eat") => |rt, descriptor, args| {
            if descriptor != "(IF)V" {
                return Err(rt.unsupported(&format!("net/minecraft/world/food/FoodData.eat{descriptor}")));
            }
            // FoodData.eat(food, saturation): food clamped to 20, saturation to the new food level.
            if let Mc::Food(id) = this(rt, args)?
                && let Some((level, saturation, _)) = rt.host.player_food(id)
            {
                let level = (level + args[1].i()).clamp(0, 20);
                rt.host.set_player_food(id, Some(level), Some((saturation + args[2].f()).clamp(0.0, level as f32)), None);
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/food/FoodData", "needsFood") => |rt, _, args| match this(rt, args)? {
            Mc::Food(id) => Ok(boolean(rt.host.player_food(id).is_some_and(|food| food.0 < 20))),
            _ => Ok(boolean(false)),
        },
        // ---- game modes ----
        ("net/minecraft/server/level/ServerPlayerGameMode", "getGameModeForPlayer" | "getPreviousGameModeForPlayer") => |rt, _, args| {
            let Mc::PlayerGameMode(id) = this(rt, args)? else { return game_type(rt, "survival") };
            let mode = rt.host.player_game_mode(id).unwrap_or_else(|| "survival".to_owned());
            game_type(rt, &mode)
        },
        ("net/minecraft/server/level/ServerPlayerGameMode", "isSurvival") => |rt, _, args| {
            let Mc::PlayerGameMode(id) = this(rt, args)? else { return Ok(boolean(true)) };
            Ok(boolean(matches!(rt.host.player_game_mode(id).as_deref(), Some("survival" | "adventure"))))
        },
        ("net/minecraft/server/level/ServerPlayerGameMode", "isCreative") => |rt, _, args| {
            let Mc::PlayerGameMode(id) = this(rt, args)? else { return Ok(boolean(false)) };
            Ok(boolean(rt.host.player_game_mode(id).as_deref() == Some("creative")))
        },
        ("net/minecraft/server/level/ServerPlayerGameMode", "changeGameModeForPlayer") => |rt, _, args| {
            let Mc::PlayerGameMode(id) = this(rt, args)? else { return Ok(boolean(false)) };
            let mode = game_type_name(&args[1]);
            let changed = rt.host.player_game_mode(id).as_deref() != Some(mode.as_str());
            let name = rt.host.player_name(id).unwrap_or_default();
            rt.host.run_command(&Sender::Console, &format!("gamemode {mode} {name}"));
            Ok(boolean(changed))
        },
        ("net/minecraft/world/level/GameType", "getName" | "getSerializedName") => |_, _, args| Ok(string(game_type_name(&args[0]))),
        ("net/minecraft/world/level/GameType", "getId") => |_, _, args| Ok(Value::I(["survival", "creative", "adventure", "spectator"].iter().position(|mode| *mode == game_type_name(&args[0])).unwrap_or(0) as i32)),
        ("net/minecraft/world/level/GameType", "isSurvival") => |_, _, args| Ok(boolean(matches!(game_type_name(&args[0]).as_str(), "survival" | "adventure"))),
        ("net/minecraft/world/level/GameType", "isCreative") => |_, _, args| Ok(boolean(game_type_name(&args[0]) == "creative")),
        ("net/minecraft/world/level/GameType", "isBlockPlacingRestricted") => |_, _, args| Ok(boolean(matches!(game_type_name(&args[0]).as_str(), "adventure" | "spectator"))),
        ("net/minecraft/world/level/GameType", "byId") => |rt, _, args| {
            let mode = ["survival", "creative", "adventure", "spectator"].get(args[0].i().max(0) as usize).copied().unwrap_or("survival");
            game_type(rt, mode)
        },
        ("net/minecraft/world/level/GameType", "byName") => |rt, _, args| {
            let wanted = arg_str(args, 0).unwrap_or_default();
            if ["survival", "creative", "adventure", "spectator"].contains(&wanted.as_str()) {
                game_type(rt, &wanted)
            } else if args.len() > 1 {
                Ok(args[1].clone())
            } else {
                game_type(rt, "survival")
            }
        },
        ("net/minecraft/world/level/GameType", "ordinal") => |_, _, args| Ok(Value::I(["survival", "creative", "adventure", "spectator"].iter().position(|mode| *mode == game_type_name(&args[0])).unwrap_or(0) as i32)),
        ("net/minecraft/world/level/GameType", "name" | "toString") => |_, _, args| Ok(string(game_type_name(&args[0]).to_uppercase())),
        // ---- dimension types and world clocks ----
        ("net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/Level", "dimensionType") => |rt, _, args| Ok(value(Mc::DimensionType(dimension_of(rt, args, 0)?))),
        ("net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/Level", "isBrightOutside") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            Ok(boolean(rt.host.is_bright_outside(&dimension)))
        },
        ("net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/Level", "isDarkOutside") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            Ok(boolean(rt.host.default_clock(&dimension).is_some() && !rt.host.is_bright_outside(&dimension)))
        },
        ("net/minecraft/server/level/ServerLevel" | "net/minecraft/world/level/Level", "getDayTime" | "getOverworldClockTime" | "getDefaultClockTime") => |rt, _, args| {
            let dimension = dimension_of(rt, args, 0)?;
            Ok(Value::J(rt.host.day_time(&dimension)))
        },
        ("net/minecraft/world/level/dimension/DimensionType", "defaultClock") => |rt, _, args| {
            let Mc::DimensionType(dimension) = this(rt, args)? else { return Ok(Value::of(Obj::new(Kind::Optional(None)))) };
            Ok(Value::of(Obj::new(Kind::Optional(rt.host.default_clock(&dimension).map(|clock| Obj::new(Kind::Mc(Mc::Clock(clock))))))))
        },
        ("net/minecraft/world/level/dimension/DimensionType", "hasFixedTime") => |rt, _, args| {
            let Mc::DimensionType(dimension) = this(rt, args)? else { return Ok(boolean(false)) };
            Ok(boolean(rt.host.default_clock(&dimension).is_none()))
        },
        ("net/minecraft/world/level/dimension/DimensionType", "hasSkyLight") => |rt, _, args| Ok(boolean(matches!(this(rt, args)?, Mc::DimensionType(dimension) if dimension == "minecraft:overworld"))),
        ("net/minecraft/world/level/dimension/DimensionType", "hasCeiling") => |rt, _, args| Ok(boolean(matches!(this(rt, args)?, Mc::DimensionType(dimension) if dimension == "minecraft:the_nether"))),
        ("net/minecraft/world/level/dimension/DimensionType", "minY") => |rt, _, args| Ok(Value::I(if matches!(this(rt, args)?, Mc::DimensionType(dimension) if dimension == "minecraft:overworld") { -64 } else { 0 })),
        ("net/minecraft/world/level/dimension/DimensionType", "height") => |rt, _, args| Ok(Value::I(if matches!(this(rt, args)?, Mc::DimensionType(dimension) if dimension == "minecraft:overworld") { 384 } else { 256 })),
        ("net/minecraft/world/level/dimension/DimensionType", "logicalHeight") => |rt, _, args| Ok(Value::I(match this(rt, args)? {
            Mc::DimensionType(dimension) if dimension == "minecraft:overworld" => 384,
            Mc::DimensionType(dimension) if dimension == "minecraft:the_nether" => 128,
            _ => 256,
        })),
        ("net/minecraft/world/level/dimension/DimensionType", "coordinateScale") => |rt, _, args| Ok(Value::D(if matches!(this(rt, args)?, Mc::DimensionType(dimension) if dimension == "minecraft:the_nether") { 8.0 } else { 1.0 })),
        ("net/minecraft/core/Holder" | "net/minecraft/core/Holder$Reference", "value") => |rt, _, args| match this(rt, args)? {
            clock @ Mc::Clock(_) => Ok(value(clock)),
            _ => Err(rt.unsupported("Holder.value for this holder")),
        },
        ("net/minecraft/core/Holder" | "net/minecraft/core/Holder$Reference", "unwrapKey") => |rt, _, args| match this(rt, args)? {
            Mc::Clock(clock) => Ok(Value::of(Obj::new(Kind::Optional(Some(Obj::new(Kind::Mc(Mc::ResourceKey(clock, String::new())))))))),
            _ => Err(rt.unsupported("Holder.unwrapKey for this holder")),
        },
        ("net/minecraft/server/MinecraftServer", "clockManager") => |_, _, _| Ok(value(Mc::MinecraftValue("ServerClockManager"))),
        ("net/minecraft/world/clock/ServerClockManager" | "net/minecraft/world/clock/ClockManager", "moveToTimeMarker") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            let marker = handle_text(rt, args, 2)?;
            let result = match rt.host.move_clock_to_marker(&clock, &marker) {
                0 => "NO_TIME_MARKER_FOUND",
                1 => "NOT_MOVED",
                _ => "MOVED",
            };
            rt.get_static("net/minecraft/world/clock/ServerClockManager$MoveResult", result, "Lnet/minecraft/world/clock/ServerClockManager$MoveResult;")
        },
        ("net/minecraft/world/clock/ServerClockManager" | "net/minecraft/world/clock/ClockManager", "isAtTimeMarker") => |rt, _, args| {
            // At a marker when moving to it would not move the clock: ask without moving, by moving back afterwards.
            let clock = clock_of(rt, args, 1)?;
            let marker = handle_text(rt, args, 2)?;
            let before = rt.host.clock_ticks(&clock);
            let result = rt.host.move_clock_to_marker(&clock, &marker);
            rt.host.set_clock_ticks(&clock, before);
            Ok(boolean(result == 1))
        },
        ("net/minecraft/world/clock/ServerClockManager" | "net/minecraft/world/clock/ClockManager", "getTotalTicks") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            Ok(Value::J(rt.host.clock_ticks(&clock)))
        },
        ("net/minecraft/world/clock/ServerClockManager", "setTotalTicks") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            rt.host.set_clock_ticks(&clock, args[2].j());
            Ok(Value::Void)
        },
        ("net/minecraft/world/clock/ServerClockManager", "addTicks") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            let ticks = rt.host.clock_ticks(&clock) + i64::from(args[2].i());
            rt.host.set_clock_ticks(&clock, ticks);
            Ok(Value::Void)
        },
        ("net/minecraft/world/clock/ServerClockManager", "setPaused") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            rt.host.set_clock_paused(&clock, args[2].z());
            Ok(Value::Void)
        },
        ("net/minecraft/world/clock/ServerClockManager", "setRate") => |rt, _, args| {
            let clock = clock_of(rt, args, 1)?;
            rt.host.set_clock_rate(&clock, args[2].f());
            Ok(Value::Void)
        },
        // ---- tab list packets ----
        ("net/minecraft/network/protocol/game/ClientboundPlayerInfoUpdatePacket", "createPlayerInitializing" | "createSinglePlayerInitializing") => |rt, _, args| {
            let players = players_in(rt, &args[0])?;
            Ok(value(Mc::InfoPacket(crate::host::PlayerInfoPacket::Add(players))))
        },
        ("net/minecraft/network/protocol/game/ClientboundPlayerInfoUpdatePacket", "<init>") => |rt, _, args| {
            // (actions, players) or (action, player): Calcite sends the full entry, which covers every action.
            let players = players_in(rt, &args[2])?;
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::InfoPacket(crate::host::PlayerInfoPacket::Add(players))));
            }
            Ok(Value::Void)
        },
        ("net/minecraft/network/protocol/game/ClientboundPlayerInfoRemovePacket", "<init>") => |rt, _, args| {
            let mut ids = Vec::new();
            for item in crate::inherit::elements(rt, &args[1])? {
                if let Some(obj) = item.r()
                    && let Kind::Uuid(id) = &*obj.borrow()
                {
                    ids.push(*id);
                }
            }
            if let Some(target) = args[0].r() {
                target.replace(Kind::Mc(Mc::InfoPacket(crate::host::PlayerInfoPacket::Remove(ids))));
            }
            Ok(Value::Void)
        },
        ("net/minecraft/network/protocol/game/ClientboundPlayerInfoRemovePacket", "profileIds") => |rt, _, args| match this(rt, args)? {
            Mc::InfoPacket(crate::host::PlayerInfoPacket::Remove(ids)) => Ok(jdk::new_list(ids.into_iter().map(|id| Value::of(Obj::new(Kind::Uuid(id)))).collect())),
            _ => Ok(jdk::new_list(Vec::new())),
        },
        ("net/minecraft/world/entity/EntityType", "getDimensions") => |_, _, _| Ok(value(Mc::MinecraftValue("EntityDimensions.PLAYER"))),
        ("net/minecraft/world/entity/EntityType", "getWidth") => |_, _, _| Ok(Value::F(0.6)),
        ("net/minecraft/world/entity/EntityType", "getHeight") => |_, _, _| Ok(Value::F(1.8)),
        ("net/minecraft/world/entity/EntityDimensions", "width") => |_, _, _| Ok(Value::F(0.6)),
        ("net/minecraft/world/entity/EntityDimensions", "height") => |_, _, _| Ok(Value::F(1.8)),
        ("net/minecraft/world/entity/EntityDimensions", "eyeHeight") => |_, _, _| Ok(Value::F(1.62)),
        ("net/minecraft/world/entity/player/Abilities", "getFlyingSpeed") => |rt, _, args| match this(rt, args)? {
            Mc::Abilities(id) => Ok(Value::F(rt.host.player_abilities(id).unwrap_or_default().flying_speed)),
            _ => Ok(Value::F(0.05)),
        },
        ("net/minecraft/world/entity/player/Abilities", "getWalkingSpeed") => |rt, _, args| match this(rt, args)? {
            Mc::Abilities(id) => Ok(Value::F(rt.host.player_abilities(id).unwrap_or_default().walking_speed)),
            _ => Ok(Value::F(0.1)),
        },
        ("net/minecraft/world/entity/player/Abilities", "setFlyingSpeed") => |rt, _, args| {
            if let Mc::Abilities(id) = this(rt, args)? {
                let mut abilities = rt.host.player_abilities(id).unwrap_or_default();
                abilities.flying_speed = args[1].f();
                rt.host.set_player_abilities(id, abilities);
            }
            Ok(Value::Void)
        },
        ("net/minecraft/world/entity/player/Abilities", "setWalkingSpeed") => |rt, _, args| {
            if let Mc::Abilities(id) = this(rt, args)? {
                let mut abilities = rt.host.player_abilities(id).unwrap_or_default();
                abilities.walking_speed = args[1].f();
                rt.host.set_player_abilities(id, abilities);
            }
            Ok(Value::Void)
        },
        ("net/minecraft/server/level/ServerPlayer" | "net/minecraft/world/entity/player/Player", "nameAndId" | "getGameProfile") => |rt, _, args| Ok(value(Mc::GameProfile(player_of(rt, args, 0)?))),
        ("net/minecraft/server/level/ServerLevel", "updateSleepingPlayerList") => |_, _, _| Ok(Value::Void),
        // Packets a mod builds itself are game objects Calcite has no model of: they are not sent, and the server
        // log says so once per packet type.
        ("net/minecraft/server/players/PlayerList", "broadcastAll" | "broadcast") | ("net/minecraft/server/network/ServerGamePacketListenerImpl" | "net/minecraft/server/network/ServerCommonPacketListenerImpl", "send") => |rt, _, args| {
            // Packets Calcite models (boss bars, the tab list): to the connection's player, or to everyone.
            let modelled = args.get(1).and_then(Value::r).and_then(|obj| obj.as_mc()).filter(|packet| matches!(packet, Mc::BossPacket(_) | Mc::InfoPacket(_)));
            if let Some(packet) = modelled {
                let players = match this(rt, args)? {
                    Mc::PacketListener(id) | Mc::Player(id) => vec![id],
                    _ => rt.host.players(),
                };
                for player in players {
                    match &packet {
                        Mc::BossPacket(packet) => rt.host.send_boss_packet(player, packet),
                        Mc::InfoPacket(packet) => rt.host.send_player_info(player, packet),
                        _ => {}
                    }
                }
                return Ok(Value::Void);
            }
            let packet = args.iter().skip(1).find_map(Value::r).map(|obj| rt.class_name(&obj)).unwrap_or_default();
            if rt.state.warned.insert(format!("packet {packet}")) {
                let name = rt.state.mods.get(rt.state.current).map_or("?", |def| def.id);
                rt.host.log(LogLevel::Warn, name, &format!("a {} built by the mod is not sent: Calcite has no model of that packet", packet.rsplit('/').next().unwrap_or(&packet)));
            }
            Ok(Value::Void)
        },
        ("java/net/http/HttpClient", "newBuilder" | "newHttpClient") | ("java/net/http/HttpRequest", "newBuilder") => |_, descriptor, _| Ok(Value::of(Obj::new(Kind::Opaque(descriptor.rsplit(")L").next().unwrap_or("java/net/http/HttpClient").trim_end_matches(';').to_owned())))),
        ("java/net/http/HttpClient$Builder" | "java/net/http/HttpRequest$Builder", "build") => |_, descriptor, _| Ok(Value::of(Obj::new(Kind::Opaque(descriptor.rsplit(")L").next().unwrap_or("java/net/http/HttpClient").trim_end_matches(';').to_owned())))),
        ("java/net/http/HttpClient$Builder" | "java/net/http/HttpRequest$Builder", _) => |_, _, args| Ok(args[0].clone()),
        ("java/net/http/HttpResponse$BodyHandlers" | "java/net/http/HttpRequest$BodyPublishers", _) => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/net/http/HttpResponse$BodyHandler".to_owned())))),
        // Converted mods have no network access: requests fail as an unreachable host would.
        ("java/net/http/HttpClient", "send") => |rt, _, _| Err(rt.throwable("java/net/ConnectException", Some("network access is not available to converted mods".to_owned()))),
        ("java/net/http/HttpClient", "sendAsync") => |rt, _, _| {
            let failure = rt.throwable("java/net/ConnectException", Some("network access is not available to converted mods".to_owned()));
            Ok(Value::of(Obj::new(Kind::Failed(failure.0))))
        },
        ("java/net/URI", "toURL" | "resolve" | "normalize") => |_, _, args| Ok(args[0].clone()),
        ("net/minecraft/world/level/dimension/DimensionType", "getStorageFolder") => |rt, _, args| {
            // Where a dimension's files live inside the world directory, as in vanilla.
            let dimension = args[0].r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            let root = match args[1].r() {
                Some(obj) => std::path::PathBuf::from(jdk::text_of(rt, &obj)),
                None => return Err(rt.null_pointer()),
            };
            let folder = match dimension.as_str() {
                "minecraft:overworld" => root,
                "minecraft:the_nether" => root.join("DIM-1"),
                "minecraft:the_end" => root.join("DIM1"),
                other => {
                    let (namespace, path) = other.split_once(':').unwrap_or(("minecraft", other));
                    root.join("dimensions").join(namespace).join(path)
                }
            };
            Ok(crate::io::path_value(folder))
        },
        ("net/minecraft/locale/Language", "loadFromJson") => |rt, _, args| {
            // Reads a language file and hands each entry to the consumer, as the game does: `%1$d`-style placeholders
            // become `%1$s`, since translations format every argument as a string.
            let text = crate::bytes::take_text(rt, &args[0])?;
            let parsed: serde_json::Value = serde_json::from_str(&text).map_err(|error| rt.throwable("com/google/gson/JsonParseException", Some(error.to_string())))?;
            let consumer = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let pattern = crate::regex::compile(rt, "%(\\d+\\$)?[\\d.]*[df]", 0)?;
            if let serde_json::Value::Object(entries) = parsed {
                for (key, entry) in entries {
                    let raw = match entry {
                        serde_json::Value::String(text) => text,
                        other => other.to_string(),
                    };
                    let fixed = crate::regex::replace_all_text(rt, &pattern, &raw, "%$1s")?;
                    rt.call_functional(&consumer, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[string(key), string(fixed)])?;
                }
            }
            Ok(Value::Void)
        },
        // The server's registries: the game's built-in ones are the converted BuiltInRegistries; the data-driven ones
        // (biomes, structures, template pools, ...) are Calcite's own and not open to mods yet, so they are absent.
        ("net/minecraft/core/RegistryAccess" | "net/minecraft/core/RegistryAccess$Frozen" | "net/minecraft/core/HolderLookup$Provider" | "net/minecraft/core/HolderGetter$Provider", "lookup") => |rt, _, args| {
            let registries = rt.get_static("net/minecraft/core/registries/BuiltInRegistries", "REGISTRY", "Lnet/minecraft/core/Registry;")?;
            let found = if registries.r().is_some_and(|obj| matches!(&*obj.borrow(), Kind::Instance { .. })) {
                rt.invoke(Call::Interface, "net/minecraft/core/Registry", "getOptional", "(Lnet/minecraft/resources/ResourceKey;)Ljava/util/Optional;", &[registries, args[1].clone()])?
            } else {
                Value::of(Obj::new(Kind::Optional(None)))
            };
            let absent = found.r().is_some_and(|obj| matches!(&*obj.borrow(), Kind::Optional(None)));
            if absent && matches!(this(rt, args)?, Mc::MinecraftValue(STAND_IN_REGISTRIES)) {
                return Ok(Value::of(Obj::new(Kind::Optional(Some(Obj::new(Kind::Mc(Mc::StandInRegistry(key_id(&args[1])))))))));
            }
            Ok(found)
        },
        // The registries the provider has: the built-in ones (the stand-ins are made as they are asked for).
        ("net/minecraft/core/RegistryAccess" | "net/minecraft/core/RegistryAccess$Frozen" | "net/minecraft/core/HolderLookup$Provider" | "net/minecraft/core/HolderGetter$Provider", "listRegistryKeys") => |rt, _, _| {
            let registries = rt.get_static("net/minecraft/core/registries/BuiltInRegistries", "REGISTRY", "Lnet/minecraft/core/Registry;")?;
            if !registries.r().is_some_and(|obj| matches!(&*obj.borrow(), Kind::Instance { .. })) {
                return Ok(Value::of(Obj::new(Kind::Stream(Vec::new()))));
            }
            let keys = rt.invoke(Call::Interface, "net/minecraft/core/Registry", "registryKeySet", "()Ljava/util/Set;", &[registries])?;
            Ok(Value::of(Obj::new(Kind::Stream(crate::inherit::elements(rt, &keys)?))))
        },
        // A stand-in for a data-driven registry (`Mc::StandInRegistry`).
        ("net/minecraft/core/HolderGetter" | "net/minecraft/core/HolderLookup" | "net/minecraft/core/HolderLookup$RegistryLookup", "get" | "getOrThrow") => |rt, descriptor, args| {
            if !matches!(this(rt, args)?, Mc::StandInRegistry(_)) {
                return Err(rt.unsupported("a registry lookup Calcite does not model"));
            }
            let made = if descriptor.starts_with("(Lnet/minecraft/tags/TagKey;") {
                rt.invoke(Call::Static, "net/minecraft/core/HolderSet", "emptyNamed", "(Lnet/minecraft/core/HolderOwner;Lnet/minecraft/tags/TagKey;)Lnet/minecraft/core/HolderSet$Named;", &[args[0].clone(), args[1].clone()])?
            } else {
                rt.invoke(Call::Static, "net/minecraft/core/Holder$Reference", "createStandAlone", "(Lnet/minecraft/core/HolderOwner;Lnet/minecraft/resources/ResourceKey;)Lnet/minecraft/core/Holder$Reference;", &[args[0].clone(), args[1].clone()])?
            };
            if descriptor.ends_with(")Ljava/util/Optional;") {
                return Ok(Value::of(Obj::new(Kind::Optional(made.r()))));
            }
            Ok(made)
        },
        ("net/minecraft/core/HolderLookup" | "net/minecraft/core/HolderLookup$RegistryLookup", "listElements" | "listTags" | "listElementIds" | "listTagIds") => |rt, _, args| match this(rt, args)? {
            Mc::StandInRegistry(_) => Ok(Value::of(Obj::new(Kind::Stream(Vec::new())))),
            _ => Err(rt.unsupported("a registry lookup Calcite does not model")),
        },
        ("net/minecraft/core/HolderLookup$RegistryLookup", "key") => |rt, _, args| match this(rt, args)? {
            Mc::StandInRegistry(registry) => Ok(value(Mc::ResourceKey(registry, ROOT.to_owned()))),
            _ => Err(rt.unsupported("a registry lookup Calcite does not model")),
        },
        ("net/minecraft/core/HolderLookup$RegistryLookup", "registryLifecycle") => |rt, _, _| rt.invoke(Call::Static, "com/mojang/serialization/Lifecycle", "stable", "()Lcom/mojang/serialization/Lifecycle;", &[]),
        ("net/minecraft/core/HolderOwner" | "net/minecraft/core/HolderGetter" | "net/minecraft/core/HolderLookup" | "net/minecraft/core/HolderLookup$RegistryLookup", "canSerialize") => |rt, _, args| {
            Ok(boolean(matches!((this(rt, args)?, handle(rt, args, 1)?), (Mc::StandInRegistry(left), Mc::StandInRegistry(right)) if left == right)))
        },
        ("net/minecraft/core/RegistryAccess", "fromRegistryOfRegistries") => |_, _, _| Ok(value(Mc::MinecraftValue("RegistryAccess"))),
        ("net/minecraft/resources/ResourceKey", "create") => |rt, _, args| {
            let id = args.get(1).and_then(Value::r).map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            Ok(value(Mc::ResourceKey(id, key_id(&args[0]))))
        },
        // A key in another registry named after this one: the same identifier, its path suffixed or rewritten.
        ("net/minecraft/resources/ResourceKey", "dependent") => |rt, descriptor, args| {
            let Mc::ResourceKey(id, _) = this(rt, args)? else {
                return Err(rt.null_pointer());
            };
            let (namespace, path) = id.split_once(':').map_or(("minecraft".to_owned(), id.clone()), |(namespace, path)| (namespace.to_owned(), path.to_owned()));
            let path = if descriptor.contains("Ljava/lang/String;") {
                format!("{path}{}", jdk::arg_str(args, 2).ok_or_else(|| rt.null_pointer())?)
            } else {
                let operator = args[2].r().ok_or_else(|| rt.null_pointer())?;
                let rewritten = rt.call_functional(&operator, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[string(path)])?;
                rewritten.r().map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default()
            };
            Ok(value(Mc::ResourceKey(format!("{namespace}:{path}"), key_id(&args[1]))))
        },
        ("net/minecraft/resources/ResourceKey", "createRegistryKey") => |rt, _, args| {
            let id = args.first().and_then(Value::r).map(|obj| jdk::text_of(rt, &obj)).unwrap_or_default();
            Ok(value(Mc::ResourceKey(id, ROOT.to_owned())))
        },
        ("net/fabricmc/loader/api/Version", "getFriendlyString" | "toString") => |rt, _, args| match this(rt, args)? {
            Mc::Version(version) => Ok(string(version)),
            _ => Ok(string("")),
        },
        ("net/fabricmc/fabric/api/event/EventFactory", "createArrayBacked") => |rt, descriptor, args| {
            let factory = args.last().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            let key = format!("custom:{}:{}", rt.state.current, rt.state.event_factories.len());
            let _ = descriptor;
            rt.state.event_factories.insert(key.clone(), factory);
            Ok(value(Mc::Event(key)))
        },
        ("net/fabricmc/fabric/api/event/EventFactory", "createWithPhases" | "createLoop") => |rt, _, args| {
            let factory = args.iter().rev().find_map(|arg| arg.r().filter(|obj| matches!(&*obj.borrow(), Kind::Lambda(_)))).ok_or_else(|| rt.null_pointer())?;
            let key = format!("custom:{}:{}", rt.state.current, rt.state.event_factories.len());
            rt.state.event_factories.insert(key.clone(), factory);
            Ok(value(Mc::Event(key)))
        },
        ("net/fabricmc/fabric/api/event/EventFactory", "isProfilingEnabled") => |_, _, _| Ok(boolean(false)),
        // Packet codecs only matter to clients with the mod; vanilla clients never receive mod packets.
        (owner, _) if owner.starts_with("net/minecraft/network/codec/") || owner.starts_with("net/minecraft/network/protocol/common/custom/") => |_, descriptor, _| Ok(if descriptor.ends_with(")V") { Value::Void } else { value(Mc::MinecraftValue("network codec")) }),
        ("net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry", _) => |_, _, args| Ok(args.get(1).cloned().unwrap_or_else(|| value(Mc::MinecraftValue("PayloadTypeRegistry")))),
        ("net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking" | "net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking" | "net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking", "registerGlobalReceiver" | "registerReceiver") => |_, _, _| Ok(boolean(true)),
        ("net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking" | "net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking", "send") => |_, _, _| Ok(Value::Void),
        ("net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking" | "net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking", "canSend") => |_, _, _| Ok(boolean(false)),
        ("net/fabricmc/fabric/api/networking/v1/PlayerLookup", "all") => |rt, _, _| Ok(jdk::new_list(rt.host.players().into_iter().map(|id| value(Mc::Player(id))).collect())),
        ("net/fabricmc/fabric/api/networking/v1/PlayerLookup", "world" | "tracking" | "around") => |rt, _, _| Ok(jdk::new_list(rt.host.players().into_iter().map(|id| value(Mc::Player(id))).collect())),
        ("net/fabricmc/loader/api/FabricLoader", "isDevelopmentEnvironment") => |_, _, _| Ok(boolean(false)),
        ("net/neoforged/fml/ModList", "get") => |_, _, _| Ok(value(Mc::MinecraftValue("ModList"))),
        ("net/neoforged/fml/ModList", "isLoaded") => |rt, _, args| {
            let id = arg_str(args, 1).unwrap_or_default();
            Ok(boolean(rt.state.mods.iter().any(|def| def.id == id) || matches!(id.as_str(), "minecraft" | "neoforge")))
        },
        ("net/neoforged/fml/ModContainer", "getModId") => |rt, _, args| match this(rt, args)? {
            Mc::ModContainer(id) => Ok(string(id)),
            _ => Ok(string("")),
        },
        ("net/neoforged/fml/ModContainer", "getEventBus") => |_, _, _| Ok(value(Mc::EventBus { game: false })),
        ("net/neoforged/fml/ModContainer", "registerConfig" | "registerExtensionPoint") => |_, _, _| Ok(Value::Void),
        ("net/minecraftforge/fml/javafmlmod/FMLJavaModLoadingContext", "get") => |_, _, _| Ok(value(Mc::LoadingContext)),
        ("net/minecraftforge/fml/javafmlmod/FMLJavaModLoadingContext", "getModEventBus") => |_, _, _| Ok(value(Mc::EventBus { game: false })),
        ("net/fabricmc/api/ModInitializer" | "net/fabricmc/api/DedicatedServerModInitializer", "<init>") => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}

fn player_of_profile(rt: &Rt<'_>, args: &[Value]) -> JResult<u128> {
    match this(rt, args)? {
        Mc::GameProfile(id) | Mc::Player(id) => Ok(id),
        _ => Err(rt.null_pointer()),
    }
}

fn logger_call(rt: &mut Rt<'_>, level: LogLevel, args: &[Value]) -> JResult<Value> {
    let name = match this(rt, args)? {
        Mc::Logger(name) => name,
        _ => "mod".to_owned(),
    };
    log_formatted(rt, &name, level, args)
}

fn player_block(rt: &mut Rt<'_>, args: &[Value], below: i32) -> JResult<Value> {
    let id = player_of(rt, args, 0)?;
    let ([x, y, z], _) = rt.host.player_position(id).unwrap_or(([0.0; 3], String::new()));
    Ok(value(Mc::BlockPos([x.floor() as i32, y.floor() as i32 - below, z.floor() as i32])))
}

fn stack_count(rt: &Rt<'_>, args: &[Value], update: fn(i32, i32) -> i32) -> JResult<Value> {
    let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
    if let Kind::Mc(Mc::ItemStack { count, .. }) = &mut *target.borrow_mut() {
        *count = update(*count, args[1].i());
    }
    Ok(Value::Void)
}

fn step(rt: &Rt<'_>, descriptor: &str, args: &[Value], direction: [i32; 3]) -> JResult<Value> {
    let [x, y, z] = position_of(rt, args, 0)?;
    let distance = if descriptor.starts_with("(I)") { args[1].i() } else { 1 };
    Ok(value(Mc::BlockPos([x + direction[0] * distance, y + direction[1] * distance, z + direction[2] * distance])))
}

fn player_axis(rt: &mut Rt<'_>, args: &[Value], axis: usize) -> JResult<Value> {
    let id = player_of(rt, args, 0)?;
    Ok(Value::D(rt.host.player_position(id).map_or(0.0, |(position, _)| position[axis])))
}

/// A `GameType` constant by its name (`creative`), the same object every time, so `==` works.
fn game_type(rt: &mut Rt<'_>, mode: &str) -> JResult<Value> {
    let field = leak(mode.to_uppercase());
    rt.get_static("net/minecraft/world/level/GameType", field, "Lnet/minecraft/world/level/GameType;")
}

/// The name of a `GameType` value (`creative`).
fn game_type_name(value: &Value) -> String {
    match value.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::MinecraftValue(name)) => name.rsplit('.').next().unwrap_or("survival").to_lowercase(),
        _ => "survival".to_owned(),
    }
}

fn clock_of(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<String> {
    match handle(rt, args, index)? {
        Mc::Clock(clock) | Mc::ResourceKey(clock, _) => Ok(clock),
        _ => Err(rt.throwable("java/lang/IllegalArgumentException", Some("not a world clock".to_owned()))),
    }
}

/// The name a handle stands for: an identifier or a resource key.
fn handle_text(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<String> {
    match handle(rt, args, index)? {
        Mc::ResourceKey(name, _) | Mc::Identifier(name) => Ok(name),
        _ => Err(rt.throwable("java/lang/IllegalArgumentException", Some("not a resource key".to_owned()))),
    }
}

fn vec_of(rt: &Rt<'_>, args: &[Value], index: usize) -> JResult<[f64; 3]> {
    match handle(rt, args, index)? {
        Mc::Vec3(position) => Ok(position),
        Mc::BlockPos(position) => Ok(position.map(f64::from)),
        _ => {
            let found = args.get(index).and_then(Value::r).map_or_else(|| "null".to_owned(), |obj| rt.class_name(&obj));
            Err(rt.throwable("java/lang/ClassCastException", Some(format!("{found} is not a Vec3"))))
        }
    }
}

/// `Vec3.xRot`/`yRot`/`zRot`: a rotation about one axis, with Mth's table sines as vanilla's Vec3 uses them.
fn vec_rotate(rt: &mut Rt<'_>, args: &[Value], rotate: fn([f64; 3], f64, f64) -> [f64; 3]) -> JResult<Value> {
    let a = vec_of(rt, args, 0)?;
    let radians = f64::from(args[1].f());
    Ok(value(Mc::Vec3(rotate(a, f64::from(crate::mth::cos(radians)), f64::from(crate::mth::sin(radians))))))
}

fn vec_combine(rt: &Rt<'_>, descriptor: &str, args: &[Value], combine: fn(f64, f64) -> f64) -> JResult<Value> {
    let a = vec_of(rt, args, 0)?;
    let b = if descriptor.starts_with("(DDD)") { [args[1].d(), args[2].d(), args[3].d()] } else { vec_of(rt, args, 1)? };
    Ok(value(Mc::Vec3([combine(a[0], b[0]), combine(a[1], b[1]), combine(a[2], b[2])])))
}

fn vec_axis(rt: &Rt<'_>, args: &[Value], axis: usize) -> JResult<Value> {
    match this(rt, args)? {
        Mc::Vec3(position) => Ok(Value::D(position[axis])),
        _ => Ok(Value::D(0.0)),
    }
}

fn identifier_part(rt: &Rt<'_>, args: &[Value], part: usize) -> JResult<String> {
    match this(rt, args)? {
        Mc::Identifier(id) | Mc::Item(id) | Mc::Block(id) | Mc::ResourceKey(id, _) => Ok(id.split(':').nth(part).unwrap_or_default().to_owned()),
        _ => Ok(String::new()),
    }
}

fn give_stack(rt: &mut Rt<'_>, player: u128, stack: &Value) -> JResult<Value> {
    let (item, count) = match stack.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::ItemStack { item, count }) => (item, count),
        Some(Mc::Item(item)) => (item, 1),
        _ => return Ok(boolean(false)),
    };
    Ok(boolean(rt.host.give(player, &item, count)))
}

/// The bounds a numeric argument type was made with.
fn argument_bound(rt: &Rt<'_>, args: &[Value], maximum: bool) -> JResult<Value> {
    match this(rt, args)? {
        Mc::ArgumentType(ArgKind::Int { min, max }) => Ok(Value::I(if maximum { max } else { min })),
        Mc::ArgumentType(ArgKind::Double { min, max }) => Ok(Value::D(if maximum { max } else { min })),
        _ => Err(rt.unsupported("the bounds of this argument type")),
    }
}

fn argument_method(owner: &str, name: &str) -> Option<Native> {
    let simple = owner.rsplit('/').next().unwrap_or(owner);
    let native: Native = match (simple, name) {
        ("StringArgumentType", "word") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Word))),
        ("StringArgumentType", "string") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Quoted))),
        ("StringArgumentType", "greedyString") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Greedy))),
        ("IntegerArgumentType", "integer") => |_, _, args| Ok(value(Mc::ArgumentType(ArgKind::Int {
            min: args.first().map_or(i32::MIN, Value::i),
            max: args.get(1).map_or(i32::MAX, Value::i),
        }))),
        ("IntegerArgumentType" | "DoubleArgumentType", "getMinimum") => |rt, _, args| argument_bound(rt, args, false),
        ("IntegerArgumentType" | "DoubleArgumentType", "getMaximum") => |rt, _, args| argument_bound(rt, args, true),
        ("LongArgumentType", "longArg") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Long))),
        ("DoubleArgumentType", "doubleArg") => |_, _, args| Ok(value(Mc::ArgumentType(ArgKind::Double {
            min: args.first().map_or(f64::MIN, Value::d),
            max: args.get(1).map_or(f64::MAX, Value::d),
        }))),
        ("FloatArgumentType", "floatArg") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Float))),
        ("BoolArgumentType", "bool") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Bool))),
        ("EntityArgument", "player") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Player))),
        ("EntityArgument", "players") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Players))),
        ("EntityArgument", "entity" | "entities") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Entity))),
        ("BlockPosArgument", "blockPos") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::BlockPos))),
        ("Vec3Argument", "vec3") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Vec3))),
        ("MessageArgument", "message") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Message))),
        // Text components typed as JSON, read to the end of the line.
        ("ComponentArgument", "textComponent") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Greedy))),
        ("ComponentArgument", "getRawComponent" | "getResolvedComponent" | "getComponent") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            let raw = context_argument(rt, &args[0], &name)?;
            let raw = raw.r().and_then(|obj| obj.as_str()).unwrap_or_default();
            let parsed = serde_json::from_str::<serde_json::Value>(&raw).ok().and_then(|json| Text::from_json(&json));
            match parsed {
                Some(text) => Ok(component(text)),
                None => Err(rt.throwable("com/mojang/brigadier/exceptions/CommandSyntaxException", Some(format!("Invalid chat component: {raw}")))),
            }
        },
        ("IdentifierArgument", "id") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Identifier))),
        ("DimensionArgument", "dimension") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Dimension))),
        ("GameProfileArgument", "gameProfile") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Players))),
        ("GameProfileArgument", "getGameProfiles") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            let players = context_argument(rt, &args[0], &name)?;
            let ids: Vec<Value> = match players.r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::List(items) => items.iter().filter_map(|item| match item.r().and_then(|obj| obj.as_mc()) {
                        Some(Mc::Player(id)) => Some(value(Mc::GameProfile(id))),
                        _ => None,
                    }).collect(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            if ids.is_empty() {
                return Err(rt.throwable("com/mojang/brigadier/exceptions/CommandSyntaxException", Some("Unknown player".to_owned())));
            }
            Ok(jdk::new_list(ids))
        },
        ("GameModeArgument", "gameMode") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Word))),
        ("GameModeArgument", "getGameMode") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            let mode = context_argument(rt, &args[0], &name)?;
            let mode = mode.r().and_then(|obj| obj.as_str()).unwrap_or_default();
            game_type(rt, &mode)
        },
        ("TimeArgument", "time") => |_, _, _| Ok(value(Mc::ArgumentType(ArgKind::Int { min: 0, max: i32::MAX }))),
        (_, "getString" | "getInteger" | "getLong" | "getDouble" | "getFloat" | "getBool" | "getPlayer" | "getPlayers" | "getEntity" | "getEntities" | "getBlockPos" | "getLoadedBlockPos" | "getSpawnablePos" | "getVec3" | "getMessage" | "getId" | "getDimension") => |rt, _, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            context_argument(rt, &args[0], &name)
        },
        _ => return None,
    };
    Some(native)
}

fn context_argument(rt: &mut Rt<'_>, context: &Value, name: &str) -> JResult<Value> {
    let parsed = match context.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::Context { args, .. }) => args.into_iter().find(|(arg, _)| arg == name).map(|(_, value)| value),
        _ => None,
    };
    let Some(parsed) = parsed else {
        return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("No such argument '{name}' exists on this command"))));
    };
    Ok(match parsed {
        Arg::Str(text) => string(text),
        Arg::Int(value) => Value::I(value),
        Arg::Long(value) => Value::J(value),
        Arg::Double(value) => Value::D(value),
        Arg::Bool(value) => boolean(value),
        Arg::Player(id) => value(Mc::Player(id)),
        Arg::Players(ids) => jdk::new_list(ids.into_iter().map(|id| value(Mc::Player(id))).collect()),
        Arg::Pos(position) => value(Mc::BlockPos(position)),
        Arg::Vec3(position) => value(Mc::Vec3(position)),
        Arg::Id(id) => value(Mc::Identifier(id)),
    })
}

/// The event class a NeoForge `addListener(Consumer)` lambda listens for: the type of its last parameter.
fn listener_event_class(callback: &Obj) -> Option<String> {
    match &*callback.borrow() {
        Kind::Lambda(lambda) => {
            let descriptor = match &lambda.target {
                crate::value::Target::Mod { descriptor, .. } | crate::value::Target::Outside { descriptor, .. } => *descriptor,
                crate::value::Target::Construct { descriptor, .. } => *descriptor,
            };
            crate::descriptor::parameters(descriptor).last().map(|parameter| crate::descriptor::class_of(parameter).to_owned())
        }
        _ => None,
    }
}

/// Where a NeoForge or Forge event class is fired from, as a key shared with Fabric's events.
pub fn neoforge_event_key(class: &str) -> String {
    let simple = class.rsplit('/').next().unwrap_or(class);
    let key = match simple {
        "PlayerEvent$PlayerLoggedInEvent" => "join",
        "PlayerEvent$PlayerLoggedOutEvent" => "leave",
        "ServerChatEvent" => "chat",
        "ServerTickEvent$Pre" | "TickEvent$ServerTickEvent$Pre" => "tick_start",
        "ServerTickEvent$Post" | "TickEvent$ServerTickEvent$Post" | "TickEvent$ServerTickEvent" => "tick_end",
        "BlockEvent$BreakEvent" => "break",
        "RegisterCommandsEvent" => "commands",
        "ServerStartingEvent" => "starting",
        "ServerStartedEvent" => "started",
        "ServerStoppingEvent" => "stopping",
        "ServerStoppedEvent" => "stopped",
        "FMLCommonSetupEvent" | "FMLDedicatedServerSetupEvent" => "setup",
        "LivingDeathEvent" => "death",
        other => other,
    };
    format!("neoforge:{key}")
}

fn game_event(rt: &Rt<'_>, args: &[Value]) -> JResult<(Obj, GameEventData)> {
    let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    let data = match obj.as_mc() {
        Some(Mc::GameEvent(data)) => data,
        _ => return Err(rt.null_pointer()),
    };
    Ok((obj, data))
}

fn game_event_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "getEntity" | "getPlayer" => |rt, _, args| Ok(game_event(rt, args)?.1.player.map_or_else(Value::null, |id| value(Mc::Player(id)))),
        "getUsername" => |rt, _, args| {
            let id = game_event(rt, args)?.1.player;
            Ok(string(id.and_then(|id| rt.host.player_name(id)).unwrap_or_default()))
        },
        "getRawText" => |rt, _, args| Ok(string(game_event(rt, args)?.1.text.unwrap_or_default())),
        "getMessage" => |rt, _, args| Ok(component(Text::literal(game_event(rt, args)?.1.text.unwrap_or_default()))),
        "getServer" => |_, _, _| Ok(value(Mc::Server)),
        "getLevel" => |rt, _, args| Ok(value(Mc::Level(game_event(rt, args)?.1.dimension.unwrap_or_else(|| "minecraft:overworld".to_owned())))),
        "getPos" => |rt, _, args| Ok(value(Mc::BlockPos(game_event(rt, args)?.1.position.unwrap_or_default()))),
        "getState" => |rt, _, args| Ok(value(Mc::BlockState(game_event(rt, args)?.1.block.unwrap_or_default()))),
        "getDispatcher" => |_, _, _| Ok(value(Mc::Dispatcher)),
        "getBuildContext" | "getCommandSelection" => |_, _, _| Ok(value(Mc::MinecraftValue("commands"))),
        "setCanceled" => |rt, _, args| {
            let (obj, _) = game_event(rt, args)?;
            if let Kind::Mc(Mc::GameEvent(data)) = &mut *obj.borrow_mut() {
                data.cancelled = args[1].z();
            }
            Ok(Value::Void)
        },
        "isCanceled" => |rt, _, args| Ok(boolean(game_event(rt, args)?.1.cancelled)),
        "enqueueWork" => |rt, _, args| {
            if let Some(task) = args.last().and_then(Value::r) {
                rt.call_functional(&task, "run", "()V", &[])?;
            }
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

/// An argument value as Java code receives it, for building contexts.
pub fn argument_value(arg: &Arg) -> Ref {
    Some(match arg {
        Arg::Str(text) => Obj::string(text.clone()),
        other => Obj::mc(Mc::MinecraftValue(leak(format!("{other:?}")))),
    })
}

fn tri_state(rt: &mut Rt<'_>, flag: Option<bool>) -> JResult<Value> {
    let name = match flag {
        Some(true) => "TRUE",
        Some(false) => "FALSE",
        None => "DEFAULT",
    };
    rt.get_static("net/fabricmc/fabric/api/util/TriState", name, "Lnet/fabricmc/fabric/api/util/TriState;")
}

fn tri_of(rt: &Rt<'_>, args: &[Value]) -> JResult<Option<bool>> {
    match this(rt, args)? {
        Mc::MinecraftValue(name) if name.ends_with(".TRUE") => Ok(Some(true)),
        Mc::MinecraftValue(name) if name.ends_with(".FALSE") => Ok(Some(false)),
        _ => Ok(None),
    }
}

fn border(rt: &mut Rt<'_>, args: &[Value]) -> JResult<(f64, f64, f64)> {
    match this(rt, args)? {
        Mc::WorldBorder(dimension) => Ok(rt.host.world_border(&dimension)),
        _ => Ok((0.0, 0.0, 59_999_968.0)),
    }
}

fn world_border_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "getCenterX" => |rt, _, args| Ok(Value::D(border(rt, args)?.0)),
        "getCenterZ" => |rt, _, args| Ok(Value::D(border(rt, args)?.1)),
        "getSize" => |rt, _, args| Ok(Value::D(border(rt, args)?.2)),
        "getMinX" => |rt, _, args| border(rt, args).map(|(x, _, size)| Value::D(x - size / 2.0)),
        "getMaxX" => |rt, _, args| border(rt, args).map(|(x, _, size)| Value::D(x + size / 2.0)),
        "getMinZ" => |rt, _, args| border(rt, args).map(|(_, z, size)| Value::D(z - size / 2.0)),
        "getMaxZ" => |rt, _, args| border(rt, args).map(|(_, z, size)| Value::D(z + size / 2.0)),
        "getLerpTarget" => |rt, _, args| Ok(Value::D(border(rt, args)?.2)),
        "getAbsoluteMaxSize" => |_, _, _| Ok(Value::I(29_999_984)),
        "isWithinBounds" => |rt, descriptor, args| {
            let (x, z, size) = border(rt, args)?;
            let (px, pz) = if descriptor.starts_with("(Lnet/minecraft/core/BlockPos;)") {
                let [bx, _, bz] = position_of(rt, args, 1)?;
                (f64::from(bx), f64::from(bz))
            } else if descriptor.starts_with("(II)") {
                (f64::from(args[1].i()), f64::from(args[2].i()))
            } else {
                (args[1].d(), args[2].d())
            };
            let half = size / 2.0;
            Ok(boolean(px >= x - half && px < x + half && pz >= z - half && pz < z + half))
        },
        "getDamagePerBlock" => |_, _, _| Ok(Value::D(0.2)),
        "getSafeZone" => |_, _, _| Ok(Value::D(5.0)),
        "getWarningBlocks" => |_, _, _| Ok(Value::I(5)),
        "getWarningTime" => |_, _, _| Ok(Value::I(15)),
        _ => return None,
    };
    Some(native)
}

/// Adds a top-level command, merging into one of the same name as Brigadier does.
fn register_node(rt: &mut Rt<'_>, node: CommandNode) {
    let index = rt.state.current;
    match rt.state.commands.iter_mut().find(|(_, existing)| existing.name == node.name) {
        Some((_, existing)) => {
            if node.executes.is_some() {
                existing.executes = node.executes;
            }
            if node.redirect.is_some() {
                existing.redirect = node.redirect;
            }
            for child in node.children {
                existing.add_child(child);
            }
        }
        None => rt.state.commands.push((index, node)),
    }
}

fn is_attachment_target(owner: &str) -> bool {
    owner == "net/fabricmc/fabric/api/attachment/v1/AttachmentTarget" || owner.starts_with("net/minecraft/")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Attach {
    Get,
    GetOrThrow,
    GetOrCreate,
    GetOrElse,
    GetOrSet,
    GetOrGet,
    Has,
    Set,
    Remove,
    Modify,
}

/// Fabric attachment methods on any attachment target, keyed by the target and the attachment type.
fn attachment_call(rt: &mut Rt<'_>, args: &[Value], op: Attach) -> JResult<Value> {
    let target = handle(rt, args, 0)?;
    let (id, initializer) = match handle(rt, args, 1)? {
        Mc::Attachment(id, initializer) => (id, initializer),
        _ => return Err(rt.unsupported("this attachment type")),
    };
    let key = (format!("attachment:{}", target.attachment_key()), id.clone());
    let current = rt.state.attachments.get(&key).cloned().filter(|value| value.r().is_some());
    Ok(match op {
        Attach::Get => current.unwrap_or_else(Value::null),
        Attach::GetOrThrow => current.ok_or_else(|| rt.throwable("java/lang/NullPointerException", Some(format!("No value attached for {id}"))))?,
        Attach::Has => boolean(current.is_some()),
        Attach::GetOrElse => current.unwrap_or_else(|| args[2].clone()),
        Attach::GetOrSet | Attach::GetOrGet | Attach::GetOrCreate => match current {
            Some(found) => found,
            None => {
                let made = match op {
                    Attach::GetOrSet => args[2].clone(),
                    Attach::GetOrGet => {
                        let supplier = args[2].r().ok_or_else(|| rt.null_pointer())?;
                        rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?
                    }
                    _ => {
                        let supplier = initializer.ok_or_else(|| rt.throwable("java/lang/IllegalArgumentException", Some(format!("Attachment {id} has no initializer"))))?;
                        rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?
                    }
                };
                rt.state.attachments.insert(key, made.clone());
                made
            }
        },
        Attach::Set => {
            let previous = current.unwrap_or_else(Value::null);
            rt.state.attachments.insert(key, args[2].clone());
            previous
        }
        Attach::Remove => {
            rt.state.attachments.remove(&key);
            current.unwrap_or_else(Value::null)
        }
        Attach::Modify => {
            let function = args[2].r().ok_or_else(|| rt.null_pointer())?;
            let changed = rt.call_functional(&function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[current.clone().unwrap_or_else(Value::null)])?;
            rt.state.attachments.insert(key, changed.clone());
            current.unwrap_or_else(Value::null)
        }
    })
}

/// Time since the process started, for `Util.getMillis` and `Util.getNanos` (the game's monotonic clocks).
fn monotonic() -> std::time::Duration {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed()
}

/// Runs a native. A native that fails in Rust (an index past the arguments, say) becomes a Java `InternalError`
/// rather than taking the server down.
fn run_native(native: Native, rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| native(rt, descriptor, args))) {
        Ok(result) => result,
        Err(panic) => {
            let message = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned())).unwrap_or_default();
            Err(rt.throwable("java/lang/InternalError", Some(format!("Calcite bridge failure in {descriptor}: {message}"))))
        }
    }
}
