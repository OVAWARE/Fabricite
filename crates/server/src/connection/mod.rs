mod authenticator;
mod configuration;
mod handshake;
mod login;
mod play;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use calcite_protocol::crypto::Cipher;
use calcite_protocol::legacy::{self, LegacyPing};
use calcite_protocol::{Component, Compressor, Decompressor, MAX_UNCOMPRESSED, frame_into, frame_too_large, split_frame};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{Instant, MissedTickBehavior, interval, sleep_until};

use crate::log;
use crate::messages::{Command, ConnectionId, EXCEEDED_RATE, Event, Link, SharedPacket, internal_exception};
use crate::network::NetworkState;
use crate::outbox::Outbox;
use login::LoginState;


const CHALLENGE_BYTES: usize = 4;
const RATE_PERIOD: std::time::Duration = std::time::Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Continue,
    Close,
    /// The client acknowledged reconfiguration for a restart: stop reading and hand the connection over.
    Park,
}

enum Ended {
    Closed(Component),
    Parked(TcpStream, Vec<u8>),
}

/// Keep-alive ids Calcite uses while a connection is parked across a restart. Real ones are millisecond clocks.
pub(crate) const PARKED_KEEP_ALIVE: i64 = 0x4341_4C43_0000_0000;
const PARKED_KEEP_ALIVE_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

fn closed_by_client() -> Component {
    Component::translatable("multiplayer.disconnect.generic", Vec::new())
}

enum Phase {
    Handshake,
    Status { requested: bool },
    Login(LoginState),
    Configuration,
    Play,
}

struct Compression {
    threshold: usize,
    compressor: Compressor,
    decompressor: Decompressor,
}

struct Connection<'a> {
    id: ConnectionId,
    address: SocketAddr,
    state: &'a NetworkState,
    phase: Phase,
    out: Vec<u8>,
    scratch: Vec<u8>,
    compression: Option<Compression>,
    commands: Option<Outbox>,
    joined: bool,
    link: Arc<Link>,
    closed_by: Option<Component>,
    requested_name: Option<String>,
    challenge: [u8; CHALLENGE_BYTES],
    cipher: Option<Cipher>,
    handoff: Option<Box<crate::messages::HandOff>>,
}

struct OpenConnection<'a>(&'a AtomicUsize);

impl Drop for OpenConnection<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

pub async fn run(
    stream: TcpStream,
    address: SocketAddr,
    id: ConnectionId,
    state: Arc<NetworkState>,
) {
    let _open = OpenConnection(&state.open);
    let outbox = Outbox::new();
    let mut connection = Connection {
        id,
        address,
        state: &state,
        phase: Phase::Handshake,
        out: Vec::new(),
        scratch: Vec::new(),
        compression: None,
        commands: Some(outbox.clone()),
        joined: false,
        link: Arc::new(Link::default()),
        closed_by: None,
        requested_name: None,
        challenge: [0; CHALLENGE_BYTES],
        cipher: None,
        handoff: None,
    };
    let ended = connection.serve(stream, &outbox, Vec::new()).await;
    connection.finish(ended, &outbox);
}

/// Picks a connection back up after a kickless restart: keeps the client alive while the server starts, then sends it
/// through configuration again and into the world.
pub async fn resume(
    stream: TcpStream,
    parcel: crate::restart::Parcel,
    id: ConnectionId,
    mut ready: tokio::sync::watch::Receiver<Option<Arc<NetworkState>>>,
) {
    let mut held = Held {
        cipher: parcel.cipher().and_then(|state| Cipher::resume(&state)),
        compression: parcel.threshold.map(|threshold| Compression { threshold, compressor: Compressor::default(), decompressor: Decompressor::default() }),
        buffer: parcel.pending(),
        stashed: Vec::new(),
    };
    let mut stream = stream;
    let state = loop {
        if let Some(state) = ready.borrow().clone() {
            break Some(state);
        }
        tokio::select! {
            changed = ready.changed() => {
                if changed.is_err() {
                    break None;
                }
            }
            () = tokio::time::sleep(crate::clock::real(PARKED_KEEP_ALIVE_EVERY)) => {
                if held.keep_alive(&mut stream).await.is_err() {
                    return;
                }
            }
            read = held.read(&mut stream) => {
                if read.is_err() {
                    return;
                }
            }
        }
    };
    let Some(state) = state else {
        let reason = Component::translatable("disconnect.genericReason", vec![Component::Text("The server failed to restart".to_owned())]);
        let _ = held.send(&mut stream, &calcite_protocol::configuration::disconnect(&reason)).await;
        return;
    };
    let _open = OpenConnection(&state.open);
    state.open.fetch_add(1, Ordering::Relaxed);
    let outbox = Outbox::new();
    let address = parcel.socket_address();
    let mut connection = Connection {
        id,
        address,
        state: &state,
        phase: Phase::Configuration,
        out: Vec::new(),
        scratch: Vec::new(),
        compression: held.compression.take(),
        commands: Some(outbox.clone()),
        joined: true,
        link: Arc::new(Link::default()),
        closed_by: None,
        requested_name: Some(parcel.name.clone()),
        challenge: [0; CHALLENGE_BYTES],
        cipher: held.cipher.take(),
        handoff: None,
    };
    let resumed = Event::Resumed {
        id,
        address,
        commands: outbox.clone(),
        link: Arc::clone(&connection.link),
        profile: parcel.profile(),
        information: parcel.information(),
        at: crate::clock::Moment::now(),
    };
    if state.events.send(resumed).is_err() {
        return;
    }
    for packet in &state.sync.start {
        connection.send(packet);
    }
    for packet in std::mem::take(&mut held.stashed) {
        if connection.receive_configuration(&packet) != Flow::Continue {
            break;
        }
    }
    let ended = connection.serve(stream, &outbox, std::mem::take(&mut held.buffer)).await;
    connection.finish(ended, &outbox);
}

/// A parked connection while the restarted server starts: it answers nothing but keeps the client from timing out.
struct Held {
    cipher: Option<Cipher>,
    compression: Option<Compression>,
    buffer: Vec<u8>,
    stashed: Vec<Vec<u8>>,
}

impl Held {
    async fn send(&mut self, stream: &mut TcpStream, packet: &[u8]) -> std::io::Result<()> {
        let mut body = Vec::new();
        let packet = match &mut self.compression {
            Some(compression) => {
                compression.compressor.encode(packet, compression.threshold, &mut body).map_err(|error| std::io::Error::other(error.java_message()))?;
                body.as_slice()
            }
            None => packet,
        };
        let mut out = Vec::new();
        frame_into(&mut out, packet).map_err(|_| std::io::Error::other("frame too large"))?;
        if let Some(cipher) = &mut self.cipher {
            cipher.encrypt(&mut out);
        }
        stream.write_all(&out).await
    }

    async fn keep_alive(&mut self, stream: &mut TcpStream) -> std::io::Result<()> {
        let challenge = PARKED_KEEP_ALIVE | (std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_millis() as i64) & 0xFFFF_FFFF);
        self.send(stream, &calcite_protocol::configuration::keep_alive(challenge)).await
    }

    /// Reads what the client sends, answering nothing: our keep-alive replies are dropped and anything else waits.
    async fn read(&mut self, stream: &mut TcpStream) -> std::io::Result<()> {
        let unread = self.buffer.len();
        if stream.read_buf(&mut self.buffer).await? == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        if let Some(cipher) = &mut self.cipher {
            cipher.decrypt(&mut self.buffer[unread..]);
        }
        let mut consumed = 0;
        while let Ok(Some((header, length))) = split_frame(&self.buffer[consumed..]) {
            let start = consumed + header;
            consumed = start + length;
            let body = &self.buffer[start..consumed];
            let mut decompressed = Vec::new();
            let packet = match &mut self.compression {
                Some(compression) => {
                    if compression.decompressor.decode(body, compression.threshold, &mut decompressed).is_err() {
                        return Err(std::io::Error::other("bad compressed packet"));
                    }
                    decompressed.as_slice()
                }
                None => body,
            };
            match calcite_protocol::configuration::Serverbound::decode(packet) {
                Ok(calcite_protocol::configuration::Serverbound::KeepAlive(challenge)) if challenge & PARKED_KEEP_ALIVE == PARKED_KEEP_ALIVE => {}
                _ => self.stashed.push(packet.to_vec()),
            }
        }
        self.buffer.drain(..consumed);
        Ok(())
    }
}

impl Connection<'_> {
    fn finish(&mut self, ended: Ended, outbox: &Outbox) {
        outbox.close();
        match ended {
            Ended::Closed(reason) => {
                if self.joined {
                    self.link.close(reason.clone());
                    let _ = self.state.events.send(Event::Closed { id: self.id, reason });
                }
            }
            Ended::Parked(stream, pending) => {
                let Some(handoff) = self.handoff.take() else {
                    return;
                };
                let Ok(stream) = stream.into_std() else {
                    return;
                };
                let parcel = crate::restart::Parcel::new(
                    &handoff.profile,
                    &handoff.information,
                    self.address,
                    self.cipher.as_ref().map(Cipher::state),
                    self.compression.as_ref().map(|compression| compression.threshold),
                    &pending,
                );
                let handoffs = &self.state.handoffs;
                handoffs.parked.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((parcel, stream));
                handoffs.arrived.notify_one();
            }
        }
    }

    async fn serve(
        &mut self,
        mut stream: TcpStream,
        outbox: &Outbox,
        initial: Vec<u8>,
    ) -> Ended {
        let mut taken = Vec::new();
        let _ = stream.set_nodelay(true);
        let mut buffer = initial;
        buffer.reserve(1024);
        let mut first_read = true;
        let mut deadline = Instant::now() + crate::clock::real(self.state.read_timeout);
        let mut second = interval(crate::clock::real(RATE_PERIOD));
        second.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let unread = buffer.len();
            let flow = tokio::select! {
                read = stream.read_buf(&mut buffer) => {
                    match read {
                        Ok(0) => return Ended::Closed(closed_by_client()),
                        Err(_) => return Ended::Closed(internal_exception(crate::log::connection_reset())),
                        Ok(_) => {}
                    }
                    if let Some(cipher) = &mut self.cipher {
                        cipher.decrypt(&mut buffer[unread..]);
                    }
                    deadline = Instant::now() + crate::clock::real(self.state.read_timeout);
                    if first_read {
                        first_read = false;
                        if let Some(reply) = self.legacy_reply(&buffer) {
                            let _ = stream.write_all(&reply).await;
                            return Ended::Closed(closed_by_client());
                        }
                    }
                    self.receive_frames(&mut buffer)
                }
                () = outbox.ready() => {
                    outbox.swap(&mut taken);
                    let mut flow = Flow::Continue;
                    for command in taken.drain(..) {
                        if flow == Flow::Continue && self.handoff.is_none() {
                            flow = self.command(command).await;
                        }
                    }
                    flow
                }
                () = sleep_until(deadline) => return Ended::Closed(Component::translatable("disconnect.timeout", Vec::new())),
                _ = second.tick(), if !self.joined => {
                    if self.link.over_rate_limit(self.state.rate_limit) {
                        self.disconnect(&Component::translatable(EXCEEDED_RATE, Vec::new()))
                    } else {
                        Flow::Continue
                    }
                }
            };
            if !self.out.is_empty() {
                if stream.write_all(&self.out).await.is_err() {
                    return Ended::Closed(internal_exception(crate::log::connection_reset()));
                }
                self.out.clear();
            }
            if flow == Flow::Close {
                return Ended::Closed(self.closed_by.take().unwrap_or_else(closed_by_client));
            }
            if flow == Flow::Park {
                return Ended::Parked(stream, buffer);
            }
        }
    }

    fn legacy_reply(&self, buffer: &[u8]) -> Option<Vec<u8>> {
        if !self.state.live.replies_to_status() {
            return None;
        }
        let replies = self.state.replies.current();
        Some(match legacy::detect(buffer)? {
            LegacyPing::Before1_3 => replies.legacy_before_1_3.clone(),
            LegacyPing::Since1_4 => replies.legacy_since_1_4.clone(),
        })
    }

    fn receive_frames(&mut self, buffer: &mut Vec<u8>) -> Flow {
        let mut consumed = 0;
        let mut flow = Flow::Continue;
        while flow == Flow::Continue {
            match split_frame(&buffer[consumed..]) {
                Err(error) => flow = self.fail(error.java_message()),
                Ok(None) => break,
                Ok(Some((header, length))) => {
                    let start = consumed + header;
                    consumed = start + length;
                    flow = self.receive(&buffer[start..consumed]);
                }
            }
        }
        buffer.drain(..consumed);
        flow
    }

    fn receive(&mut self, body: &[u8]) -> Flow {
        let mut decompressed = Vec::new();
        let packet = match &mut self.compression {
            None => body,
            Some(compression) => {
                let decoded =
                    compression
                        .decompressor
                        .decode(body, compression.threshold, &mut decompressed);
                if let Err(error) = decoded {
                    return self.fail(&error.java_message());
                }
                &decompressed
            }
        };
        if packet.is_empty() {
            return Flow::Continue;
        }
        let flow = match self.phase {
            Phase::Handshake => self.receive_handshake(packet),
            Phase::Status { requested } => self.receive_status(packet, requested),
            Phase::Login(state) => self.receive_login(packet, state),
            Phase::Configuration => self.receive_configuration(packet),
            Phase::Play => self.receive_play(packet),
        };
        if flow == Flow::Continue {
            self.link.count_received();
        }
        flow
    }

    async fn command(&mut self, command: Command) -> Flow {
        match command {
            Command::HandOff(handoff) => {
                self.send(&handoff.packet);
                self.handoff = Some(handoff);
            }
            Command::Send(packet) => {
                if let Err(error) = self.try_send(&packet) {
                    return self.fail(&error);
                }
            }
            Command::SendOr(packet, fallback) => {
                if let Err(error) = self.try_send(&packet) {
                    log::warn_from(&log::network_thread(self.id), &crate::messages::undelivered(fallback.name, &error));
                    if let Err(error) = self.try_send(&fallback.packet) {
                        return self.fail(&error);
                    }
                }
            }
            Command::Skip(name, fallback) => {
                let exception = format!("io.netty.handler.codec.EncoderException: Failed to encode packet '{name}'");
                let thread = log::network_thread(self.id);
                log::error_from(&thread, &format!("Error sending packet {name}
{exception}"));
                if let Some(packet) = fallback {
                    log::warn_from(&thread, &crate::messages::undelivered(name, &format!("net.minecraft.network.SkipPacketEncoderException: {exception}")));
                    if let Err(error) = self.try_send(&packet) {
                        return self.fail(&error);
                    }
                }
            }
            Command::SendShared(packet) => {
                if let Err(error) = self.send_shared(&packet) {
                    return self.fail(&error);
                }
            }
            Command::Compress(threshold) => {
                self.send(&calcite_protocol::login::login_compression(threshold));
                self.compression = Some(Compression {
                    threshold: usize::try_from(threshold)
                        .expect("the game compresses at 0 or more"),
                    compressor: Compressor::default(),
                    decompressor: Decompressor::default(),
                });
            }
            Command::FinishLogin(packet) => {
                self.send(&packet);
                self.phase = Phase::Login(LoginState::Switching);
            }
            Command::Disconnect(reason) => return self.disconnect(&reason),
            Command::Reserved(packets) => {
                for packet in packets.await.unwrap_or_default() {
                    if let Err(error) = self.try_send(&packet) {
                        return self.fail(&error);
                    }
                }
            }
        }
        Flow::Continue
    }

    fn send(&mut self, packet: &[u8]) {
        self.try_send(packet).expect("the server's own packets fit a frame");
    }

    fn try_send(&mut self, packet: &[u8]) -> Result<(), String> {
        let Some(compression) = &mut self.compression else {
            return self.push(packet);
        };
        let mut body = std::mem::take(&mut self.scratch);
        body.clear();
        let pushed = match compression.compressor.encode(packet, compression.threshold, &mut body) {
            Ok(()) => self.push(&body),
            Err(error) => Err(error.java_message()),
        };
        self.scratch = body;
        pushed
    }

    fn send_shared(&mut self, packet: &SharedPacket) -> Result<(), String> {
        let Some(compression) = &mut self.compression else {
            return self.push(packet.bytes());
        };
        let threshold = compression.threshold;
        let length = packet.bytes().len();
        if length < threshold || length > MAX_UNCOMPRESSED {
            return self.try_send(packet.bytes());
        }
        let encoded = packet.encoded(threshold, |bytes| {
            let mut body = Vec::with_capacity(bytes.len() / 2 + 16);
            compression
                .compressor
                .encode(bytes, threshold, &mut body)
                .expect("the length was checked against the limit");
            body
        });
        match encoded {
            Some(body) => self.push(body),
            None => self.try_send(packet.bytes()),
        }
    }

    fn push(&mut self, body: &[u8]) -> Result<(), String> {
        let start = self.out.len();
        frame_into(&mut self.out, body).map_err(|_| frame_too_large(body.len()))?;
        if let Some(cipher) = &mut self.cipher {
            cipher.encrypt(&mut self.out[start..]);
        }
        Ok(())
    }

    fn notify(&self, event: Event) -> Flow {
        match self.state.events.send(event) {
            Ok(()) => Flow::Continue,
            Err(_) => Flow::Close,
        }
    }

    fn disconnect(&mut self, reason: &Component) -> Flow {
        self.closed_by = Some(reason.clone());
        match self.phase {
            Phase::Login(
                LoginState::Hello
                | LoginState::Key
                | LoginState::Authenticating
                | LoginState::Verifying,
            ) => self.send(
                &calcite_protocol::login::login_disconnect(reason)
                    .expect("disconnect reasons fit a packet"),
            ),
            Phase::Configuration => self.send(&calcite_protocol::configuration::disconnect(reason)),
            Phase::Play => self.send(&calcite_protocol::play::disconnect(reason)),
            Phase::Handshake | Phase::Status { .. } | Phase::Login(LoginState::Switching) => {}
        }
        Flow::Close
    }

    fn fail(&mut self, message: &str) -> Flow {
        self.disconnect(&internal_exception(message))
    }
}
