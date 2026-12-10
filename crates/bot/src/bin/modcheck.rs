//! `modcheck <address> <name> <seconds> [command...]`: joins as a player, runs chat commands once in game, and prints
//! every system chat message it receives. Used to check converted mods on a live server, across kickless restarts.

use std::env;
use std::net::SocketAddr;
use std::process::exit;
use std::time::{Duration, Instant};

use calcite_bot::{Client, Event};
use calcite_data::PROTOCOL_VERSION;
use calcite_data::packets::configuration::clientbound as configuration_out;
use calcite_data::packets::configuration::serverbound as configuration_in;
use calcite_data::packets::login::clientbound as login_out;
use calcite_data::packets::play::clientbound as play_out;
use calcite_data::packets::play::serverbound as play_in;
use calcite_protocol::configuration::{self, ClientInformation};
use calcite_protocol::handshake::{Intent, Intention};
use calcite_protocol::play;
use calcite_protocol::{Reader, login};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Login,
    Configuration,
    Play,
}

fn information() -> ClientInformation {
    ClientInformation { language: "en_us".to_owned(), view_distance: 2, chat_visibility: 0, chat_colors: true, model_customisation: 0, main_hand: 1, text_filtering: false, allows_listing: true, particle_status: 0 }
}

/// The readable text in a chat component's NBT, in order.
fn readable(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut run = String::new();
    for &byte in bytes {
        if (0x20..0x7f).contains(&byte) {
            run.push(char::from(byte));
        } else {
            if run.len() >= 2 && !matches!(run.as_str(), "text" | "translate" | "color" | "extra" | "with" | "bold" | "italic" | "underlined") {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&run);
            }
            run.clear();
        }
    }
    if run.len() >= 2 {
        out.push(' ');
        out.push_str(&run);
    }
    out
}

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.len() < 3 {
        eprintln!("usage: modcheck <address> <name> <seconds> [command...]");
        exit(2);
    }
    let address: SocketAddr = arguments[0].parse().expect("address like 127.0.0.1:25565");
    let name = &arguments[1];
    let until = Instant::now() + Duration::from_secs(arguments[2].parse().expect("seconds"));
    let commands: Vec<String> = arguments[3..].to_vec();
    let mut client = Client::connect(address).expect("connect");
    let intention = Intention { protocol_version: PROTOCOL_VERSION, host: "localhost".to_owned(), port: address.port(), intent: Intent::Login };
    client.send(&intention.encode().expect("handshake")).expect("send");
    client.send(&login::hello(name, 0).expect("hello")).expect("send");
    let mut state = State::Login;
    let mut configurations = 0;
    let mut sent_commands = false;
    while Instant::now() < until {
        let packet = match client.next(Duration::from_millis(200)) {
            Ok(Event::Packet(packet)) => packet,
            Ok(Event::Quiet) => continue,
            Ok(other) => {
                println!("connection ended: {other:?}");
                exit(1);
            }
            Err(error) => {
                println!("connection error: {error}");
                exit(1);
            }
        };
        let mut reader = Reader::new(&packet);
        let id = reader.varint().expect("packet id");
        match (state, id) {
            (State::Login, login_out::LOGIN_COMPRESSION) => client.enable_compression(usize::try_from(reader.varint().expect("threshold")).unwrap_or(0)),
            (State::Login, login_out::LOGIN_FINISHED) => {
                client.send(&login::login_acknowledged()).expect("send");
                client.send(&configuration::client_information(&information()).expect("information")).expect("send");
                state = State::Configuration;
                configurations += 1;
                println!("configuration #{configurations}");
            }
            (State::Login, login_out::LOGIN_DISCONNECT) | (State::Configuration, configuration_out::DISCONNECT) | (State::Play, play_out::DISCONNECT) => {
                println!("kicked: {}", readable(&packet[1..]));
                exit(1);
            }
            (State::Configuration, configuration_out::KEEP_ALIVE) => {
                let challenge = reader.i64().expect("challenge");
                client.send(&configuration::keep_alive_reply(challenge)).expect("send");
            }
            (State::Configuration, configuration_out::PING) => {
                let mut reply = vec![configuration_in::PONG as u8];
                reply.extend_from_slice(&reader.i32().expect("ping").to_be_bytes());
                client.send(&reply).expect("send");
            }
            (State::Configuration, configuration_out::SELECT_KNOWN_PACKS) => {
                let mut reply = packet.clone();
                reply[0] = configuration_in::SELECT_KNOWN_PACKS as u8;
                client.send(&reply).expect("send");
            }
            (State::Configuration, configuration_out::FINISH_CONFIGURATION) => {
                client.send(&configuration::finish_configuration_reply()).expect("send");
                state = State::Play;
                println!("playing");
            }
            (State::Play, play_out::START_CONFIGURATION) => {
                client.send(&[play_in::CONFIGURATION_ACKNOWLEDGED as u8]).expect("send");
                state = State::Configuration;
                configurations += 1;
                println!("reconfiguring (configuration #{configurations}) without a disconnect");
                sent_commands = false;
            }
            (State::Play, play_out::KEEP_ALIVE) => {
                let challenge = reader.i64().expect("challenge");
                client.send(&play::keep_alive_reply(challenge)).expect("send");
            }
            (State::Play, play_out::PLAYER_POSITION) => {
                let teleport = reader.varint().expect("teleport id");
                let position = play::Position { x: reader.f64().unwrap_or(0.0), y: reader.f64().unwrap_or(0.0), z: reader.f64().unwrap_or(0.0), yaw: 0.0, pitch: 0.0, relatives: 0 };
                client.send(&play::accept_teleportation(teleport, &position)).expect("send");
                client.send(&play::player_loaded()).expect("send");
                if !sent_commands {
                    sent_commands = true;
                    for command in &commands {
                        if let Some(text) = command.strip_prefix("say:") {
                            println!("> {text}");
                            let message = play::ChatMessage { message: text.to_owned(), timestamp: 0, salt: 0, signature: None, last_seen: play::LastSeenUpdate { offset: 0, acknowledged: 0, checksum: 1 } };
                            client.send(&play::chat(&message)).expect("send");
                        } else {
                            println!("> /{command}");
                            client.send(&play::chat_command(command)).expect("send");
                        }
                        std::thread::sleep(Duration::from_millis(150));
                    }
                }
            }
            (State::Play, play_out::SYSTEM_CHAT) => println!("chat: {}", readable(&packet[1..])),
            // What mods send besides chat: boss bars, abilities (flight) and the tab list.
            (State::Play, play_out::BOSS_EVENT) => println!("boss bar: {}", readable(&packet[1..])),
            (State::Play, play_out::PLAYER_ABILITIES) => println!("abilities: flags {:#04x}", packet.get(1).copied().unwrap_or_default()),
            (State::Play, play_out::PLAYER_INFO_REMOVE) => println!("tab list: remove"),
            (State::Play, play_out::PLAYER_INFO_UPDATE) => println!("tab list: update {}", readable(&packet[1..])),
            (State::Play, play_out::CHUNK_BATCH_FINISHED) => client.send(&play::chunk_batch_received(25.0)).expect("send"),
            _ => {}
        }
    }
    println!("done after {configurations} configuration phase(s)");
}
