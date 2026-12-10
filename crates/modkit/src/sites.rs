//! The vanilla methods Calcite runs mixin injectors for, and at which points.
//!
//! Each entry is a place in Calcite's Rust code that does what the vanilla method does; the server calls
//! [`crate::mixin::site`] there with the method's arguments. `HEAD` sites honour `ci.cancel()`.

use crate::mixin::{Point, Site};

const HEAD_TAIL: &[Point] = &[Point::Head, Point::Tail, Point::Return];
const HEAD: &[Point] = &[Point::Head];
const TAIL: &[Point] = &[Point::Tail, Point::Return];

pub static SITES: [Site; 8] = [
    Site { class: "net/minecraft/server/MinecraftServer", method: "tickServer", descriptor: "(Ljava/util/function/BooleanSupplier;)V", points: HEAD_TAIL },
    Site { class: "net/minecraft/server/MinecraftServer", method: "stopServer", descriptor: "()V", points: HEAD },
    Site { class: "net/minecraft/server/level/ServerPlayer", method: "tick", descriptor: "()V", points: HEAD_TAIL },
    Site { class: "net/minecraft/server/level/ServerPlayer", method: "die", descriptor: "(Lnet/minecraft/world/damagesource/DamageSource;)V", points: HEAD },
    Site { class: "net/minecraft/server/players/PlayerList", method: "placeNewPlayer", descriptor: "(Lnet/minecraft/network/Connection;Lnet/minecraft/server/level/ServerPlayer;Lnet/minecraft/server/network/CommonListenerCookie;)V", points: TAIL },
    Site { class: "net/minecraft/server/players/PlayerList", method: "remove", descriptor: "(Lnet/minecraft/server/level/ServerPlayer;)V", points: HEAD },
    Site { class: "net/minecraft/server/network/ServerGamePacketListenerImpl", method: "handleChat", descriptor: "(Lnet/minecraft/network/protocol/game/ServerboundChatPacket;)V", points: HEAD },
    Site { class: "net/minecraft/server/level/ServerPlayerGameMode", method: "destroyBlock", descriptor: "(Lnet/minecraft/core/BlockPos;)Z", points: HEAD },
];
