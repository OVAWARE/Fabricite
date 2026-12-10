//! Boss bars: vanilla's `BossEvent` (the bar's data), `ServerBossEvent` (a bar shown to a set of players) and the
//! `ClientboundBossEventPacket`s a mod builds and sends itself. Mod classes that extend either class get a base object
//! holding the bar, so their inherited calls work on it.

use crate::class::JResult;
use crate::host::{BossBar, BossPacket};
use crate::jdk::{Native, boolean};
use crate::mc::{self, Mc};
use crate::rt::Rt;
use crate::value::{Kind, Obj, Value};

pub const COLORS: [&str; 7] = ["PINK", "BLUE", "RED", "GREEN", "YELLOW", "PURPLE", "WHITE"];
pub const OVERLAYS: [&str; 5] = ["PROGRESS", "NOTCHED_6", "NOTCHED_10", "NOTCHED_12", "NOTCHED_20"];
const DARKEN_SCREEN: u8 = 1;
const PLAY_BOSS_MUSIC: u8 = 2;
const CREATE_WORLD_FOG: u8 = 4;

/// A bar as a base object holds it: the data, and for a `ServerBossEvent` its players and visibility.
#[derive(Clone, Debug)]
pub struct Bar {
    pub bar: BossBar,
    pub server: bool,
    pub players: Vec<u128>,
    pub visible: bool,
}

/// The bar object behind a receiver: the receiver itself, or a mod object's base.
fn bar_obj(rt: &mut Rt<'_>, value: &Value) -> JResult<Obj> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    if matches!(&*obj.borrow(), Kind::Boss(_)) {
        return Ok(obj);
    }
    match crate::inherit::base_of(&obj) {
        Some(base) if matches!(&*base.borrow(), Kind::Boss(_)) => Ok(base),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a boss bar".to_owned()))),
    }
}

fn read(rt: &mut Rt<'_>, value: &Value) -> JResult<Bar> {
    let obj = bar_obj(rt, value)?;
    let bar = match &*obj.borrow() {
        Kind::Boss(bar) => bar.clone(),
        _ => unreachable!("bar_obj checked the kind"),
    };
    Ok(bar)
}

/// Changes a bar; a server bar sends the packet that describes the change to its players.
fn change(rt: &mut Rt<'_>, value: &Value, apply: impl FnOnce(&mut BossBar) -> Option<BossPacket>) -> JResult<()> {
    let obj = bar_obj(rt, value)?;
    let (packet, players) = match &mut *obj.borrow_mut() {
        Kind::Boss(bar) => {
            let packet = apply(&mut bar.bar);
            (packet.filter(|_| bar.server && bar.visible), bar.players.clone())
        }
        _ => (None, Vec::new()),
    };
    if let Some(packet) = packet {
        for player in players {
            rt.host.send_boss_packet(player, &packet);
        }
    }
    Ok(())
}

/// The name of an enum constant the bridge passes around (`BossEvent$BossBarColor.RED`).
fn constant(rt: &Rt<'_>, value: &Value) -> String {
    match value.r().and_then(|obj| obj.as_mc()) {
        Some(Mc::MinecraftValue(name)) => name.rsplit('.').next().unwrap_or_default().to_owned(),
        _ => {
            let _ = rt;
            String::new()
        }
    }
}

fn color_value(rt: &mut Rt<'_>, index: u8) -> JResult<Value> {
    let name = COLORS.get(usize::from(index)).copied().unwrap_or("WHITE");
    rt.get_static("net/minecraft/world/BossEvent$BossBarColor", name, "Lnet/minecraft/world/BossEvent$BossBarColor;")
}

fn overlay_value(rt: &mut Rt<'_>, index: u8) -> JResult<Value> {
    let name = OVERLAYS.get(usize::from(index)).copied().unwrap_or("PROGRESS");
    rt.get_static("net/minecraft/world/BossEvent$BossBarOverlay", name, "Lnet/minecraft/world/BossEvent$BossBarOverlay;")
}

fn uuid_of(rt: &Rt<'_>, value: &Value) -> JResult<u128> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Uuid(id) => Ok(*id),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a UUID".to_owned()))),
    }
}

fn flag(rt: &mut Rt<'_>, args: &[Value], bit: u8) -> JResult<Value> {
    let on = args[1].z();
    change(rt, &args[0], |bar| {
        let properties = if on { bar.properties | bit } else { bar.properties & !bit };
        (properties != bar.properties).then(|| {
            bar.properties = properties;
            BossPacket::Properties(bar.id, properties)
        })
    })?;
    Ok(args[0].clone())
}

pub fn method(owner: &str, name: &str) -> Option<Native> {
    if !matches!(owner, "net/minecraft/world/BossEvent" | "net/minecraft/server/level/ServerBossEvent") {
        return None;
    }
    let native: Native = match name {
        "<init>" => |rt, descriptor, args| {
            // (UUID, Component, BossBarColor, BossBarOverlay); the server class decides by the owner it was built as.
            let id = uuid_of(rt, &args[1])?;
            let name = crate::text::text_of(rt, &args[2]);
            let color = COLORS.iter().position(|color| *color == constant(rt, &args[3])).unwrap_or(6) as u8;
            let overlay = OVERLAYS.iter().position(|overlay| *overlay == constant(rt, &args[4])).unwrap_or(0) as u8;
            let _ = descriptor;
            let bar = Bar { bar: BossBar { id, name, progress: 1.0, color, overlay, properties: 0 }, server: false, players: Vec::new(), visible: true };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Boss(bar));
            }
            Ok(Value::Void)
        },
        "getId" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Uuid(read(rt, &args[0])?.bar.id)))),
        "getName" => |rt, _, args| Ok(crate::text::component(read(rt, &args[0])?.bar.name)),
        "getProgress" => |rt, _, args| Ok(Value::F(read(rt, &args[0])?.bar.progress)),
        "getColor" => |rt, _, args| {
            let color = read(rt, &args[0])?.bar.color;
            color_value(rt, color)
        },
        "getOverlay" => |rt, _, args| {
            let overlay = read(rt, &args[0])?.bar.overlay;
            overlay_value(rt, overlay)
        },
        "shouldDarkenScreen" => |rt, _, args| Ok(boolean(read(rt, &args[0])?.bar.properties & DARKEN_SCREEN != 0)),
        "shouldPlayBossMusic" => |rt, _, args| Ok(boolean(read(rt, &args[0])?.bar.properties & PLAY_BOSS_MUSIC != 0)),
        "shouldCreateWorldFog" => |rt, _, args| Ok(boolean(read(rt, &args[0])?.bar.properties & CREATE_WORLD_FOG != 0)),
        "setDarkenScreen" => |rt, _, args| flag(rt, args, DARKEN_SCREEN),
        "setPlayBossMusic" => |rt, _, args| flag(rt, args, PLAY_BOSS_MUSIC),
        "setCreateWorldFog" => |rt, _, args| flag(rt, args, CREATE_WORLD_FOG),
        "setProgress" => |rt, _, args| {
            let progress = args[1].f();
            change(rt, &args[0], |bar| {
                (bar.progress != progress).then(|| {
                    bar.progress = progress;
                    BossPacket::Progress(bar.id, progress)
                })
            })?;
            Ok(Value::Void)
        },
        "setName" => |rt, _, args| {
            let name = crate::text::text_of(rt, &args[1]);
            change(rt, &args[0], |bar| {
                (bar.name != name).then(|| {
                    bar.name = name;
                    BossPacket::Name(bar.id, bar.name.clone())
                })
            })?;
            Ok(Value::Void)
        },
        "setColor" => |rt, _, args| {
            let color = COLORS.iter().position(|color| *color == constant(rt, &args[1])).unwrap_or(6) as u8;
            change(rt, &args[0], |bar| {
                (bar.color != color).then(|| {
                    bar.color = color;
                    BossPacket::Style(bar.id, bar.color, bar.overlay)
                })
            })?;
            Ok(Value::Void)
        },
        "setOverlay" => |rt, _, args| {
            let overlay = OVERLAYS.iter().position(|overlay| *overlay == constant(rt, &args[1])).unwrap_or(0) as u8;
            change(rt, &args[0], |bar| {
                (bar.overlay != overlay).then(|| {
                    bar.overlay = overlay;
                    BossPacket::Style(bar.id, bar.color, bar.overlay)
                })
            })?;
            Ok(Value::Void)
        },
        "addPlayer" => |rt, _, args| {
            let player = mc::player_id(rt, &args[1])?;
            let obj = bar_obj(rt, &args[0])?;
            let added = match &mut *obj.borrow_mut() {
                Kind::Boss(bar) if !bar.players.contains(&player) => {
                    bar.players.push(player);
                    bar.visible.then(|| BossPacket::Add(bar.bar.clone()))
                }
                _ => None,
            };
            if let Some(packet) = added {
                rt.host.send_boss_packet(player, &packet);
            }
            Ok(Value::Void)
        },
        "removePlayer" => |rt, _, args| {
            let player = mc::player_id(rt, &args[1])?;
            let obj = bar_obj(rt, &args[0])?;
            let removed = match &mut *obj.borrow_mut() {
                Kind::Boss(bar) if bar.players.contains(&player) => {
                    bar.players.retain(|known| *known != player);
                    bar.visible.then_some(BossPacket::Remove(bar.bar.id))
                }
                _ => None,
            };
            if let Some(packet) = removed {
                rt.host.send_boss_packet(player, &packet);
            }
            Ok(Value::Void)
        },
        "removeAllPlayers" => |rt, _, args| {
            let obj = bar_obj(rt, &args[0])?;
            let (players, packet) = match &mut *obj.borrow_mut() {
                Kind::Boss(bar) => (std::mem::take(&mut bar.players), bar.visible.then_some(BossPacket::Remove(bar.bar.id))),
                _ => (Vec::new(), None),
            };
            if let Some(packet) = packet {
                for player in players {
                    rt.host.send_boss_packet(player, &packet);
                }
            }
            Ok(Value::Void)
        },
        "isVisible" => |rt, _, args| Ok(boolean(read(rt, &args[0])?.visible)),
        "setVisible" => |rt, _, args| {
            let visible = args[1].z();
            let obj = bar_obj(rt, &args[0])?;
            let (players, packet) = match &mut *obj.borrow_mut() {
                Kind::Boss(bar) if bar.visible != visible => {
                    bar.visible = visible;
                    (bar.players.clone(), Some(if visible { BossPacket::Add(bar.bar.clone()) } else { BossPacket::Remove(bar.bar.id) }))
                }
                _ => (Vec::new(), None),
            };
            if let Some(packet) = packet {
                for player in players {
                    rt.host.send_boss_packet(player, &packet);
                }
            }
            Ok(Value::Void)
        },
        "getPlayers" => |rt, _, args| {
            let players = read(rt, &args[0])?.players;
            Ok(crate::jdk::new_list(players.into_iter().map(|player| mc::value(Mc::Player(player))).collect()))
        },
        "setDirty" => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}

/// `ServerBossEvent`'s constructor marks the bar as one the server shows; called after `BossEvent`'s.
pub fn mark_server(obj: &Obj) {
    if let Kind::Boss(bar) = &mut *obj.borrow_mut() {
        bar.server = true;
    }
}

/// `ClientboundBossEventPacket`'s factories.
pub fn packet_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "createAddPacket" => |rt, _, args| Ok(mc::value(Mc::BossPacket(BossPacket::Add(read(rt, &args[0])?.bar)))),
        "createRemovePacket" => |rt, _, args| Ok(mc::value(Mc::BossPacket(BossPacket::Remove(uuid_of(rt, &args[0])?)))),
        "createUpdateProgressPacket" => |rt, _, args| {
            let bar = read(rt, &args[0])?.bar;
            Ok(mc::value(Mc::BossPacket(BossPacket::Progress(bar.id, bar.progress))))
        },
        "createUpdateNamePacket" => |rt, _, args| {
            let bar = read(rt, &args[0])?.bar;
            Ok(mc::value(Mc::BossPacket(BossPacket::Name(bar.id, bar.name))))
        },
        "createUpdateStylePacket" => |rt, _, args| {
            let bar = read(rt, &args[0])?.bar;
            Ok(mc::value(Mc::BossPacket(BossPacket::Style(bar.id, bar.color, bar.overlay))))
        },
        "createUpdatePropertiesPacket" => |rt, _, args| {
            let bar = read(rt, &args[0])?.bar;
            Ok(mc::value(Mc::BossPacket(BossPacket::Properties(bar.id, bar.properties))))
        },
        _ => return None,
    };
    Some(native)
}
