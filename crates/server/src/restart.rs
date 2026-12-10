//! Kickless restarts: the server replaces itself (to load newly converted mods, an updated binary or changed settings)
//! while players stay connected.
//!
//! 1. The game saves, then moves every player into the configuration phase (`ClientboundStartConfigurationPacket`),
//!    which clients show as a short "reconfiguring" screen. Their connections park once the client acknowledges.
//! 2. A small keeper process (this binary, run as `restart-keeper`) receives the listening socket, every parked
//!    connection and its state (encryption, compression, unread bytes, profile, client settings) over a Unix socket.
//! 3. The server `exec`s itself, so it keeps its process id and stdio: systemd, Pterodactyl and terminals see one
//!    process that never stopped.
//! 4. The new server takes everything back from the keeper before it loads the world, keeps the parked clients alive
//!    with keep-alives while it starts, then configures them again (fresh registries, tags and packs, so mod changes
//!    reach clients) and puts each player back where they were saved.
//!
//! Kickless restarts need Unix (Linux, macOS, BSD) for passing sockets between processes.

use calcite_protocol::Property;
use calcite_protocol::configuration::ClientInformation;
use calcite_protocol::crypto::CipherState;
use serde::{Deserialize, Serialize};

use crate::messages::Profile;

pub const KEEPER: &str = "restart-keeper";
const ENVIRONMENT: &str = "CALCITE_RESTART";

/// A parked connection's state, enough for another process to carry it on.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Parcel {
    pub address: String,
    pub profile_id: String,
    pub name: String,
    pub properties: Vec<(String, String, Option<String>)>,
    pub language: String,
    pub view_distance: i8,
    pub chat_visibility: i32,
    pub chat_colors: bool,
    pub model_customisation: u8,
    pub main_hand: i32,
    pub text_filtering: bool,
    pub allows_listing: bool,
    pub particle_status: i32,
    pub cipher: Option<(String, String, String)>,
    pub threshold: Option<usize>,
    /// Bytes the old server read and decrypted but had not handled yet.
    pub pending: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2).filter_map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).ok()).collect()
}

impl Parcel {
    pub fn new(profile: &Profile, information: &ClientInformation, address: std::net::SocketAddr, cipher: Option<CipherState>, threshold: Option<usize>, pending: &[u8]) -> Parcel {
        Parcel {
            address: address.to_string(),
            profile_id: format!("{:032x}", profile.id),
            name: profile.name.clone(),
            properties: profile.properties.iter().map(|property| (property.name.clone(), property.value.clone(), property.signature.clone())).collect(),
            language: information.language.clone(),
            view_distance: information.view_distance,
            chat_visibility: information.chat_visibility,
            chat_colors: information.chat_colors,
            model_customisation: information.model_customisation,
            main_hand: information.main_hand,
            text_filtering: information.text_filtering,
            allows_listing: information.allows_listing,
            particle_status: information.particle_status,
            cipher: cipher.map(|state| (hex(&state.secret), hex(&state.sent), hex(&state.received))),
            threshold,
            pending: hex(pending),
        }
    }

    pub fn profile(&self) -> Profile {
        Profile {
            id: u128::from_str_radix(&self.profile_id, 16).unwrap_or(0),
            name: self.name.clone(),
            properties: self.properties.iter().map(|(name, value, signature)| Property { name: name.clone(), value: value.clone(), signature: signature.clone() }).collect(),
        }
    }

    pub fn information(&self) -> ClientInformation {
        ClientInformation {
            language: self.language.clone(),
            view_distance: self.view_distance,
            chat_visibility: self.chat_visibility,
            chat_colors: self.chat_colors,
            model_customisation: self.model_customisation,
            main_hand: self.main_hand,
            text_filtering: self.text_filtering,
            allows_listing: self.allows_listing,
            particle_status: self.particle_status,
        }
    }

    pub fn cipher(&self) -> Option<CipherState> {
        let (secret, sent, received) = self.cipher.as_ref()?;
        Some(CipherState { secret: unhex(secret).try_into().ok()?, sent: unhex(sent).try_into().ok()?, received: unhex(received).try_into().ok()? })
    }

    pub fn pending(&self) -> Vec<u8> {
        unhex(&self.pending)
    }

    pub fn socket_address(&self) -> std::net::SocketAddr {
        self.address.parse().unwrap_or_else(|_| std::net::SocketAddr::from(([0, 0, 0, 0], 0)))
    }
}

#[derive(Serialize, Deserialize)]
struct Payload {
    parcels: Vec<Parcel>,
}

/// What a restarted server takes over from the one before it.
pub struct Resumed {
    pub listener: std::net::TcpListener,
    pub connections: Vec<(Parcel, std::net::TcpStream)>,
}

#[cfg(unix)]
pub use unix::{keeper, replace_process, take_over};

#[cfg(not(unix))]
pub fn take_over() -> Option<Resumed> {
    None
}

#[cfg(not(unix))]
pub fn replace_process(_: std::net::TcpListener, _: Vec<(Parcel, std::net::TcpStream)>) -> std::io::Error {
    std::io::Error::other("kickless restarts need Unix, where sockets can move between processes")
}

#[cfg(not(unix))]
pub fn keeper(_: &[String]) -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}

#[cfg(unix)]
mod unix {
    use std::io::{self, BufRead, BufReader, IoSlice, IoSliceMut, Read, Write};
    use std::mem::MaybeUninit;
    use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitCode, Stdio};
    use std::time::Duration;

    use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer, SendAncillaryMessage, SendFlags, recvmsg, sendmsg};

    use super::{ENVIRONMENT, KEEPER, Parcel, Payload, Resumed};

    const SOCKET: &str = ".calcite-restart.sock";
    const FDS_PER_MESSAGE: usize = 200;
    const KEEPER_PATIENCE: Duration = Duration::from_secs(120);

    fn send_blob(stream: &mut UnixStream, bytes: &[u8]) -> io::Result<()> {
        stream.write_all(&(bytes.len() as u64).to_be_bytes())?;
        stream.write_all(bytes)
    }

    fn read_blob(stream: &mut UnixStream) -> io::Result<Vec<u8>> {
        let mut length = [0u8; 8];
        stream.read_exact(&mut length)?;
        let mut bytes = vec![0u8; usize::try_from(u64::from_be_bytes(length)).map_err(io::Error::other)?];
        stream.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn send_fds(stream: &UnixStream, fds: &[BorrowedFd<'_>]) -> io::Result<()> {
        for chunk in fds.chunks(FDS_PER_MESSAGE) {
            let mut space = vec![MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(FDS_PER_MESSAGE))];
            let mut control = SendAncillaryBuffer::new(&mut space);
            if !control.push(SendAncillaryMessage::ScmRights(chunk)) {
                return Err(io::Error::other("too many sockets for one message"));
            }
            sendmsg(stream, &[IoSlice::new(b"F")], &mut control, SendFlags::empty())?;
        }
        Ok(())
    }

    fn receive_fds(stream: &UnixStream, count: usize) -> io::Result<Vec<OwnedFd>> {
        let mut received = Vec::with_capacity(count);
        while received.len() < count {
            let mut space = vec![MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(FDS_PER_MESSAGE))];
            let mut control = RecvAncillaryBuffer::new(&mut space);
            let mut byte = [0u8; 1];
            let message = recvmsg(stream, &mut [IoSliceMut::new(&mut byte)], &mut control, RecvFlags::CMSG_CLOEXEC)?;
            if message.bytes == 0 {
                return Err(io::Error::other("the other side closed before sending every socket"));
            }
            for item in control.drain() {
                if let RecvAncillaryMessage::ScmRights(fds) = item {
                    received.extend(fds);
                }
            }
        }
        Ok(received)
    }

    /// Hands everything over to a keeper process. Returns the keeper's socket path and the token it expects.
    fn hand_to_keeper(listener: &std::net::TcpListener, connections: &[(Parcel, std::net::TcpStream)]) -> io::Result<(PathBuf, String)> {
        let path = std::env::current_dir()?.join(SOCKET);
        let mut token_bytes = [0u8; 16];
        getrandom::fill(&mut token_bytes).map_err(io::Error::other)?;
        let token: String = token_bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut keeper = Command::new(executable()?)
            .arg(KEEPER)
            .arg(&path)
            .arg(&token)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let mut ready = String::new();
        BufReader::new(keeper.stdout.take().ok_or_else(|| io::Error::other("no keeper output"))?).read_line(&mut ready)?;
        if ready.trim() != "ready" {
            return Err(io::Error::other(format!("the restart keeper did not start: {ready:?}")));
        }
        let mut stream = UnixStream::connect(&path)?;
        send_blob(&mut stream, token.as_bytes())?;
        let payload = Payload { parcels: connections.iter().map(|(parcel, _)| parcel.clone()).collect() };
        send_blob(&mut stream, &serde_json::to_vec(&payload).map_err(io::Error::other)?)?;
        let mut fds = vec![listener.as_fd()];
        fds.extend(connections.iter().map(|(_, stream)| stream.as_fd()));
        send_fds(&stream, &fds)?;
        let mut reply = [0u8; 2];
        stream.read_exact(&mut reply)?;
        if &reply != b"ok" {
            return Err(io::Error::other("the restart keeper refused the handover"));
        }
        Ok((path, token))
    }

    /// The binary to run again: the path it was started from, even if an update replaced the file.
    fn executable() -> io::Result<PathBuf> {
        let path = std::env::current_exe()?;
        let text = path.to_string_lossy();
        Ok(match text.strip_suffix(" (deleted)") {
            Some(original) => PathBuf::from(original),
            None => path,
        })
    }

    /// Hands the sockets to a keeper and replaces this process with a fresh start of the server binary. Only returns
    /// if that fails.
    pub fn replace_process(listener: std::net::TcpListener, connections: Vec<(Parcel, std::net::TcpStream)>) -> io::Error {
        let (path, token) = match hand_to_keeper(&listener, &connections) {
            Ok(found) => found,
            Err(error) => return error,
        };
        let executable = match executable() {
            Ok(executable) => executable,
            Err(error) => return error,
        };
        let arguments: Vec<String> = std::env::args().skip(1).collect();
        // Everything this process opened is close-on-exec; the keeper holds the sockets until the new server asks.
        Command::new(executable).args(arguments).env(ENVIRONMENT, format!("{}\n{token}", path.display())).exec()
    }

    /// In a restarted server: takes the listening socket and parked connections back from the keeper.
    pub fn take_over() -> Option<Resumed> {
        let handoff = std::env::var(ENVIRONMENT).ok()?;
        let (path, token) = handoff.split_once('\n')?;
        match receive(Path::new(path), token) {
            Ok(resumed) => Some(resumed),
            Err(error) => {
                crate::log::error(&format!("Could not take the connections back after a restart: {error}"));
                None
            }
        }
    }

    fn receive(path: &Path, token: &str) -> io::Result<Resumed> {
        let mut stream = UnixStream::connect(path)?;
        send_blob(&mut stream, token.as_bytes())?;
        let payload: Payload = serde_json::from_slice(&read_blob(&mut stream)?).map_err(io::Error::other)?;
        let mut fds = receive_fds(&stream, payload.parcels.len() + 1)?.into_iter();
        let listener = std::net::TcpListener::from(fds.next().ok_or_else(|| io::Error::other("no listening socket"))?);
        listener.set_nonblocking(true)?;
        let mut connections = Vec::with_capacity(payload.parcels.len());
        for (parcel, fd) in payload.parcels.into_iter().zip(fds) {
            let stream = std::net::TcpStream::from(fd);
            stream.set_nonblocking(true)?;
            connections.push((parcel, stream));
        }
        stream.write_all(b"ok")?;
        Ok(Resumed { listener, connections })
    }

    /// `calcite-server restart-keeper <socket> <token>`: holds the sockets between the old and the new server.
    pub fn keeper(arguments: &[String]) -> ExitCode {
        let (Some(path), Some(token)) = (arguments.first(), arguments.get(1)) else {
            eprintln!("usage: calcite-server {KEEPER} <socket> <token>");
            return ExitCode::FAILURE;
        };
        std::thread::spawn(|| {
            std::thread::sleep(KEEPER_PATIENCE);
            eprintln!("The restarted server never came back for its players; letting them go");
            std::process::exit(1);
        });
        let _ = std::fs::remove_file(path);
        let listener = match UnixListener::bind(path) {
            Ok(listener) => listener,
            Err(error) => {
                println!("failed: {error}");
                return ExitCode::FAILURE;
            }
        };
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        println!("ready");
        let _ = io::stdout().flush();
        let result = (|| -> io::Result<()> {
            let (mut old, _) = listener.accept()?;
            if read_blob(&mut old)? != token.as_bytes() {
                return Err(io::Error::other("wrong token"));
            }
            let payload_bytes = read_blob(&mut old)?;
            let payload: Payload = serde_json::from_slice(&payload_bytes).map_err(io::Error::other)?;
            let fds = receive_fds(&old, payload.parcels.len() + 1)?;
            old.write_all(b"ok")?;
            drop(old);
            loop {
                let (mut new, _) = listener.accept()?;
                if read_blob(&mut new)? != token.as_bytes() {
                    continue;
                }
                send_blob(&mut new, &payload_bytes)?;
                let borrowed: Vec<BorrowedFd<'_>> = fds.iter().map(AsFd::as_fd).collect();
                send_fds(&new, &borrowed)?;
                let mut reply = [0u8; 2];
                new.read_exact(&mut reply)?;
                return Ok(());
            }
        })();
        let _ = std::fs::remove_file(path);
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("restart keeper: {error}");
                ExitCode::FAILURE
            }
        }
    }
}
