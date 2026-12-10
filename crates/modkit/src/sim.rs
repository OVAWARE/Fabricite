//! A simulated server for converted mods: runs them through a script of game events and prints (or collects) every
//! action they take, so a conversion can be checked against what the Java mod does on a real server.
//!
//! Script lines: `join NAME`, `leave NAME`, `chat NAME TEXT`, `break NAME X Y Z BLOCK`, `tick N`,
//! `command NAME|console LINE`, `stop`, `bench EVENT N`. Lines starting with `#` are comments.

use std::collections::HashMap;
use std::time::Instant;

use crate::class::ModDef;
use crate::events::{self, GameEvent};
use crate::host::{Host, LogLevel, Sender, Text};
use crate::rt::ModState;

#[derive(Default)]
pub struct Simulated {
    names: Vec<(u128, String)>,
    positions: HashMap<u128, [f64; 3]>,
    inventory: HashMap<(u128, String), i32>,
    blocks: HashMap<[i32; 3], String>,
    ticks: i64,
    abilities: HashMap<u128, crate::host::Abilities>,
    /// Health and food (level, saturation, exhaustion) mods set; players start full.
    health: HashMap<u128, f32>,
    food: HashMap<u128, (i32, f32, f32)>,
    /// Players made operators (`op NAME` in a script): permission level 4.
    ops: Vec<u128>,
    quiet: bool,
    /// Lines collected instead of printed, when set.
    collected: Option<Vec<String>>,
}

impl Simulated {
    fn say(&mut self, line: String) {
        if self.quiet {
            return;
        }
        match &mut self.collected {
            Some(lines) => lines.push(line),
            None => println!("{line}"),
        }
    }

    fn name(&self, id: u128) -> String {
        self.names.iter().find(|(known, _)| *known == id).map(|(_, name)| name.clone()).unwrap_or_else(|| format!("{id}"))
    }
}

impl Host for Simulated {
    fn log(&mut self, level: LogLevel, logger: &str, message: &str) {
        if logger == "STDOUT" {
            self.say(message.to_owned());
        } else {
            self.say(format!("[{level:?}] {logger}: {message}"));
        }
    }
    fn players(&mut self) -> Vec<u128> {
        self.names.iter().map(|(id, _)| *id).collect()
    }
    fn player_name(&mut self, player: u128) -> Option<String> {
        self.names.iter().find(|(id, _)| *id == player).map(|(_, name)| name.clone())
    }
    fn player_by_name(&mut self, name: &str) -> Option<u128> {
        self.names.iter().find(|(_, known)| known == name).map(|(id, _)| *id)
    }
    fn player_position(&mut self, player: u128) -> Option<([f64; 3], String)> {
        self.positions.get(&player).map(|position| (*position, "minecraft:overworld".to_owned()))
    }
    fn player_health(&mut self, player: u128) -> Option<f32> {
        self.positions.contains_key(&player).then(|| self.health.get(&player).copied().unwrap_or(20.0))
    }
    fn set_player_health(&mut self, player: u128, health: f32) {
        if self.positions.contains_key(&player) {
            let health = health.clamp(0.0, 20.0);
            self.health.insert(player, health);
            self.say(format!("health of {}: {health}", self.name(player)));
        }
    }
    fn player_food(&mut self, player: u128) -> Option<(i32, f32, f32)> {
        self.positions.contains_key(&player).then(|| self.food.get(&player).copied().unwrap_or((20, 5.0, 0.0)))
    }
    fn set_player_food(&mut self, player: u128, level: Option<i32>, saturation: Option<f32>, exhaustion: Option<f32>) {
        if let Some(mut food) = self.player_food(player) {
            food = (level.unwrap_or(food.0), saturation.unwrap_or(food.1), exhaustion.unwrap_or(food.2));
            self.food.insert(player, food);
            self.say(format!("food of {}: {} {} {}", self.name(player), food.0, food.1, food.2));
        }
    }
    fn tell(&mut self, player: u128, text: &Text, overlay: bool) {
        self.say(format!("tell {}{}: {}", self.name(player), if overlay { " (action bar)" } else { "" }, text.plain()));
    }
    fn broadcast(&mut self, text: &Text) {
        self.say(format!("broadcast: {}", text.plain()));
    }
    fn reply(&mut self, sender: &Sender, text: &Text, failure: bool) {
        let to = match sender {
            Sender::Console => "console".to_owned(),
            Sender::Player(id) => self.name(*id),
        };
        self.say(format!("reply {to}{}: {}", if failure { " (failure)" } else { "" }, text.plain()));
    }
    fn give(&mut self, player: u128, item: &str, count: i32) -> bool {
        *self.inventory.entry((player, item.to_owned())).or_default() += count;
        self.say(format!("give {} {count} {item}", self.name(player)));
        true
    }
    fn count_item(&mut self, player: u128, item: &str) -> i32 {
        self.inventory.get(&(player, item.to_owned())).copied().unwrap_or(0)
    }
    fn block(&mut self, _: &str, position: [i32; 3]) -> String {
        self.blocks.get(&position).cloned().unwrap_or_else(|| "minecraft:air".to_owned())
    }
    fn set_block(&mut self, dimension: &str, position: [i32; 3], block: &str) -> bool {
        self.blocks.insert(position, block.to_owned());
        self.say(format!("setblock {dimension} {position:?} {block}"));
        true
    }
    fn run_command(&mut self, sender: &Sender, command: &str) -> i32 {
        self.say(format!("command as {sender:?}: {command}"));
        1
    }
    fn tick_count(&mut self) -> i64 {
        self.ticks
    }
    fn send_player_info(&mut self, player: u128, packet: &crate::host::PlayerInfoPacket) {
        let name = self.names.iter().find(|(id, _)| *id == player).map(|(_, name)| name.clone()).unwrap_or_default();
        self.say(format!("tab list to {name}: {packet:?}"));
    }
    fn send_boss_packet(&mut self, player: u128, packet: &crate::host::BossPacket) {
        let name = self.names.iter().find(|(id, _)| *id == player).map(|(_, name)| name.clone()).unwrap_or_default();
        let shown = match packet {
            crate::host::BossPacket::Add(bar) => format!("add {} {}", bar.name.plain(), bar.progress),
            other => format!("{other:?}"),
        };
        self.say(format!("boss bar to {name}: {shown}"));
    }
    fn player_abilities(&mut self, player: u128) -> Option<crate::host::Abilities> {
        self.names.iter().any(|(id, _)| *id == player).then(|| self.abilities.get(&player).copied().unwrap_or_default())
    }
    fn set_player_abilities(&mut self, player: u128, abilities: crate::host::Abilities) {
        let name = self.names.iter().find(|(id, _)| *id == player).map(|(_, name)| name.clone()).unwrap_or_default();
        self.say(format!("abilities {name}: may_fly={} flying={} invulnerable={}", abilities.may_fly, abilities.flying, abilities.invulnerable));
        self.abilities.insert(player, abilities);
    }
    fn day_time(&mut self, _: &str) -> i64 {
        self.ticks % 24000
    }
    fn permission_level(&mut self, sender: &Sender) -> i32 {
        match sender {
            Sender::Console => 4,
            Sender::Player(id) if self.ops.contains(id) => 4,
            Sender::Player(_) => 0,
        }
    }
}

fn fire(state: &mut ModState, host: &mut Simulated, event: &GameEvent) {
    let errors = events::fire(state, host, event).errors;
    report(host, &errors);
}

fn report(host: &mut Simulated, errors: &[String]) {
    for error in errors {
        host.say(format!("ERROR {error}"));
    }
}

/// Runs `mods` through `script`. With `collect`, the lines are returned instead of printed.
/// Runs converted programs after the mods have started, for `calcite-modrun extract`: each job is a class (named by
/// its source file, as Calcite's build scripts name their Java extractors) and the arguments for its `main`. Every
/// job runs; the ones that failed are returned with their errors.
pub fn extract(mods: Vec<&'static ModDef>, jobs: &[(String, Vec<String>)]) -> Vec<(String, String)> {
    let mut state = ModState::new(mods);
    let mut host = Simulated::default();
    let started = Instant::now();
    let errors = events::start(&mut state, &mut host);
    report(&mut host, &errors);
    eprintln!("started {} mods in {:?}", state.mods.len(), started.elapsed());
    let mut failed = Vec::new();
    for (class, args) in jobs {
        let started = Instant::now();
        let mut rt = crate::Rt::new(&mut state, &mut host);
        match rt.run_main(class, args) {
            Ok(()) => eprintln!("ran {class} in {:?}", started.elapsed()),
            Err(error) => {
                eprintln!("{class} failed: {error}");
                failed.push((class.clone(), error));
            }
        }
    }
    failed
}

pub fn run(mods: Vec<&'static ModDef>, script: &str, collect: bool) -> Vec<String> {
    let mut state = ModState::new(mods);
    let mut host = Simulated { collected: collect.then(Vec::new), ..Simulated::default() };
    let started = Instant::now();
    let errors = events::start(&mut state, &mut host);
    report(&mut host, &errors);
    eprintln!("started {} mods in {:?}", state.mods.len(), started.elapsed());
    for line in state.profile_report(std::env::var("CALCITE_PROFILE_TOP").ok().and_then(|top| top.parse().ok()).unwrap_or(60)) {
        eprintln!("[profile] {line}");
    }
    if std::env::var_os("CALCITE_COMMANDS").is_some() {
        let names: Vec<&str> = state.commands.iter().map(|(_, node)| node.name.as_str()).collect();
        eprintln!("commands: {}", names.join(" "));
    }
    fire(&mut state, &mut host, &GameEvent::ServerStarting);
    fire(&mut state, &mut host, &GameEvent::ServerStarted);
    for line in script.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let player = |host: &mut Simulated, name: &str| host.player_by_name(name).unwrap_or(0);
        match words[0] {
            "join" => {
                let id = 0x1000 + host.names.len() as u128;
                host.names.push((id, words[1].to_owned()));
                host.positions.insert(id, [10.5, 64.0, -3.2]);
                fire(&mut state, &mut host, &GameEvent::Join(id));
            }
            "op" => {
                let id = player(&mut host, words[1]);
                host.ops.push(id);
            }
            "leave" => {
                let id = player(&mut host, words[1]);
                fire(&mut state, &mut host, &GameEvent::Leave(id));
                host.names.retain(|(known, _)| *known != id);
            }
            "chat" => {
                let id = player(&mut host, words[1]);
                let text = words[2..].join(" ");
                let allowed = events::fire(&mut state, &mut host, &GameEvent::ChatAllow { player: id, text: text.clone() });
                report(&mut host, &allowed.errors.clone());
                if allowed.cancelled {
                    host.say(format!("chat cancelled"));
                } else {
                    fire(&mut state, &mut host, &GameEvent::Chat { player: id, text });
                }
            }
            "break" => {
                let id = player(&mut host, words[1]);
                let position = [words[2].parse().unwrap_or(0), words[3].parse().unwrap_or(0), words[4].parse().unwrap_or(0)];
                let block = words[5].to_owned();
                let event = GameEvent::BreakBefore { player: id, dimension: "minecraft:overworld".to_owned(), position, block: block.clone() };
                let before = events::fire(&mut state, &mut host, &event);
                report(&mut host, &before.errors.clone());
                if before.cancelled {
                    host.say(format!("break cancelled"));
                } else {
                    let event = GameEvent::BreakAfter { player: id, dimension: "minecraft:overworld".to_owned(), position, block };
                    fire(&mut state, &mut host, &event);
                }
            }
            "tick" => {
                for _ in 0..words[1].parse().unwrap_or(1) {
                    host.ticks += 1;
                    fire(&mut state, &mut host, &GameEvent::TickStart);
                    fire(&mut state, &mut host, &GameEvent::TickEnd);
                }
            }
            "command" => {
                let sender = if words[1] == "console" { Sender::Console } else { Sender::Player(player(&mut host, words[1])) };
                let line = words[2..].join(" ");
                match events::run_command(&mut state, &mut host, &sender, &line) {
                    Some(result) => host.say(format!("command result {result}")),
                    None => host.say(format!("no mod command {line}")),
                }
            }
            "bench" => {
                let count: u32 = words[2].parse().unwrap_or(1000);
                host.quiet = true;
                let started = Instant::now();
                for _ in 0..count {
                    let event = match words[1] {
                        "tick" => GameEvent::TickEnd,
                        "chat" => GameEvent::Chat { player: 0x1000, text: "ping".to_owned() },
                        _ => GameEvent::BreakAfter { player: 0x1000, dimension: "minecraft:overworld".to_owned(), position: [0, 64, 0], block: "minecraft:stone".to_owned() },
                    };
                    let _ = events::fire(&mut state, &mut host, &event);
                }
                host.quiet = false;
                let elapsed = started.elapsed();
                eprintln!("bench {} x{count}: {:?} total, {:.2} µs each", words[1], elapsed, elapsed.as_secs_f64() * 1e6 / f64::from(count));
            }
            "stop" => {
                fire(&mut state, &mut host, &GameEvent::ServerStopping);
                fire(&mut state, &mut host, &GameEvent::ServerStopped);
            }
            other => host.say(format!("unknown script line: {other}")),
        }
    }
    host.collected.take().unwrap_or_default()
}
