//! Files and text streams: `java.nio.file`, `java.io.File`, readers and writers. Mods use these for their config
//! files, so they work on the server's real files, relative to the directory it runs in.

use std::path::{Component, Path, PathBuf};

use crate::class::JResult;
use crate::jdk::{Native, arg_str, boolean, string};
use crate::rt::Rt;
use crate::value::{Array, Kind, Obj, Value};

/// A path inside a mod's jar, if the value is one.
fn resource_of(value: &Value) -> Option<(&'static str, String)> {
    let obj = value.r()?;
    match &*obj.borrow() {
        Kind::Resource { id, path } => Some((id, path.clone())),
        _ => None,
    }
}

pub fn resource_value(id: &'static str, path: &str) -> Value {
    Value::of(Obj::new(Kind::Resource { id, path: path.trim_start_matches('/').to_owned() }))
}

fn resource_bytes(rt: &Rt<'_>, id: &str, path: &str) -> Option<&'static [u8]> {
    rt.state.mods.iter().find(|def| def.id == id).and_then(|def| def.resource(path))
}

fn resource_is_directory(rt: &Rt<'_>, id: &str, path: &str) -> bool {
    let prefix = if path.is_empty() { String::new() } else { format!("{}/", path.trim_end_matches('/')) };
    rt.state.mods.iter().find(|def| def.id == id).is_some_and(|def| def.resources.iter().any(|(name, _)| name.starts_with(&prefix)))
}

/// The entries directly inside a directory of a mod's jar.
fn resource_children(rt: &Rt<'_>, id: &'static str, path: &str, deep: bool) -> Vec<Value> {
    let prefix = if path.is_empty() { String::new() } else { format!("{}/", path.trim_end_matches('/')) };
    let mut children: Vec<String> = Vec::new();
    if let Some(def) = rt.state.mods.iter().find(|def| def.id == id) {
        for (name, _) in def.resources {
            if let Some(rest) = name.strip_prefix(&prefix) {
                let mut parts = rest.split('/');
                let first = parts.next().unwrap_or_default();
                let child = format!("{prefix}{first}");
                if !children.contains(&child) {
                    children.push(child);
                }
                if deep && rest.contains('/') && !children.iter().any(|known| known == name) {
                    children.push((*name).to_owned());
                }
            }
        }
    }
    children.sort();
    children.into_iter().map(|child| resource_value(id, &child)).collect()
}

/// Finds a resource in any mod, as the class loader does for `getResource`.
pub fn find_resource(rt: &Rt<'_>, path: &str) -> Option<Value> {
    let path = path.trim_start_matches('/');
    rt.state.mods.iter().find(|def| def.resource(path).is_some()).map(|def| resource_value(def.id, path))
}

fn resource_text(rt: &Rt<'_>, value: &Value) -> Option<JResult<String>> {
    let (id, path) = resource_of(value)?;
    Some(match resource_bytes(rt, id, &path) {
        Some(bytes) => Ok(String::from_utf8_lossy(bytes).into_owned()),
        None => Err(rt.throwable("java/nio/file/NoSuchFileException", Some(format!("/{path}")))),
    })
}

fn join_resource(path: &str, more: &str) -> String {
    if more.starts_with('/') {
        return more.trim_start_matches('/').to_owned();
    }
    let mut parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    for part in more.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// A `FileTime`, kept as an instant.
fn file_time(time: Option<std::time::SystemTime>) -> Value {
    let nanos = time.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_nanos() as i128);
    Value::of(Obj::new(Kind::Instant(nanos)))
}

/// `BasicFileAttributes` methods.
pub fn attributes_method(name: &str) -> Option<Native> {
    fn metadata(rt: &Rt<'_>, args: &[Value]) -> JResult<std::fs::Metadata> {
        let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
        let path = match &*obj.borrow() {
            Kind::Attributes(path) => path.clone(),
            _ => return Err(rt.null_pointer()),
        };
        std::fs::metadata(&path).map_err(|error| io_error(rt, &path, &error))
    }
    let native: Native = match name {
        "lastModifiedTime" => |rt, _, args| Ok(file_time(metadata(rt, args)?.modified().ok())),
        "lastAccessTime" => |rt, _, args| Ok(file_time(metadata(rt, args)?.accessed().ok())),
        "creationTime" => |rt, _, args| {
            let found = metadata(rt, args)?;
            Ok(file_time(found.created().ok().or_else(|| found.modified().ok())))
        },
        "size" => |rt, _, args| Ok(Value::J(metadata(rt, args)?.len() as i64)),
        "isDirectory" => |rt, _, args| Ok(boolean(metadata(rt, args)?.is_dir())),
        "isRegularFile" => |rt, _, args| Ok(boolean(metadata(rt, args)?.is_file())),
        "isSymbolicLink" => |rt, _, args| Ok(boolean(metadata(rt, args)?.file_type().is_symlink())),
        "isOther" => |_, _, _| Ok(boolean(false)),
        "fileKey" => |_, _, _| Ok(Value::null()),
        _ => return None,
    };
    Some(native)
}

pub fn path_value(path: PathBuf) -> Value {
    Value::of(Obj::new(Kind::Path(path)))
}

pub(crate) fn path_of(rt: &mut Rt<'_>, value: &Value) -> JResult<PathBuf> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let path = match &*obj.borrow() {
        Kind::Path(path) => Some(path.clone()),
        Kind::Str(text) => Some(PathBuf::from(text)),
        _ => None,
    };
    match path {
        Some(path) => Ok(path),
        None => Ok(PathBuf::from(crate::jdk::text_of(rt, &obj))),
    }
}

pub(crate) fn io_error(rt: &Rt<'_>, path: &Path, error: &std::io::Error) -> crate::rt::Thrown {
    let class = if error.kind() == std::io::ErrorKind::NotFound { "java/nio/file/NoSuchFileException" } else { "java/io/IOException" };
    rt.throwable(class, Some(format!("{}: {error}", path.display())))
}

fn joined(base: PathBuf, more: &[Value], rt: &mut Rt<'_>) -> JResult<PathBuf> {
    let mut path = base;
    for part in more {
        if let Some(obj) = part.r() {
            let items = match &*obj.borrow() {
                Kind::Array(array) => array.values(),
                _ => vec![part.clone()],
            };
            for item in items {
                path.push(path_of(rt, &item)?);
            }
        }
    }
    Ok(path)
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Deletes a file or an empty directory, as `Files.delete` does.
fn remove(path: &Path) -> std::io::Result<()> {
    if path.is_dir() { std::fs::remove_dir(path) } else { std::fs::remove_file(path) }
}

fn reader(text: String) -> Value {
    Value::of(Obj::new(Kind::Reader { text: text.encode_utf16().collect(), at: 0, mark: 0 }))
}

fn writer(path: Option<PathBuf>, append: bool) -> Value {
    Value::of(Obj::new(Kind::Writer { path, text: String::new(), append, inner: None }))
}

/// The writer text finally lands in: a wrapping writer (`PrintWriter(StringWriter)`) passes text to the one inside.
/// The writer that holds a chain's text: the last JDK writer, which may itself pass its text on to a mod's writer.
fn innermost(obj: &Obj) -> Obj {
    let mut current = obj.clone();
    loop {
        let next = match &*current.borrow() {
            Kind::Writer { inner: Some(inner), .. } if matches!(&*inner.borrow(), Kind::Writer { .. }) => inner.clone(),
            _ => break,
        };
        current = next;
    }
    current
}

/// The mod writer at the end of a chain, if a JDK writer wraps one.
fn foreign(obj: &Obj) -> Option<Obj> {
    match &*innermost(obj).borrow() {
        Kind::Writer { inner: Some(inner), .. } if !matches!(&*inner.borrow(), Kind::Writer { .. }) => Some(inner.clone()),
        _ => None,
    }
}

/// Appends text to a writer (used by `Properties.store` and the like).
pub fn write_text(rt: &mut Rt<'_>, target: &Obj, text: &str) -> JResult<()> {
    let target = innermost(target);
    match &mut *target.borrow_mut() {
        Kind::Writer { text: buffer, .. } => {
            buffer.push_str(text);
            Ok(())
        }
        _ => Err(rt.throwable("java/io/IOException", Some("not a writer".to_owned()))),
    }?;
    flush(rt, &target)
}

fn flush(rt: &mut Rt<'_>, obj: &Obj) -> JResult<()> {
    pass_on(rt, obj, true)
}

/// Writes a chain's text out: to its file, or to the mod writer it wraps (flushing that too when asked; a JDK
/// writer's close passes its buffer on and then closes, without flushing).
fn pass_on(rt: &mut Rt<'_>, obj: &Obj, flush_target: bool) -> JResult<()> {
    let obj = innermost(obj);
    if let Some(target) = foreign(&obj) {
        // A mod's writer gets the text through its own write.
        let text = match &mut *obj.borrow_mut() {
            Kind::Writer { text, .. } => std::mem::take(text),
            _ => String::new(),
        };
        if matches!(&*target.borrow(), Kind::OutBytes { .. }) {
            // OutputStreamWriter and PrintWriter over a byte stream: the text as UTF-8.
            let target = Value::of(target);
            crate::bytes::write_all(rt, &target, text.as_bytes())?;
            if flush_target {
                rt.invoke(crate::rt::Call::Virtual, "java/io/OutputStream", "flush", "()V", &[target])?;
            }
            return Ok(());
        }
        let target = Value::of(target);
        if !text.is_empty() {
            // As a JDK writer passes its buffer on: through write(char[], int, int), which every Writer has.
            let units: Vec<u16> = text.encode_utf16().collect();
            let length = units.len() as i32;
            let array = Value::of(Obj::new(Kind::Array(Array::Char(units))));
            rt.invoke(crate::rt::Call::Virtual, "java/io/Writer", "write", "([CII)V", &[target.clone(), array, Value::I(0), Value::I(length)])?;
        }
        if flush_target {
            rt.invoke(crate::rt::Call::Virtual, "java/io/Writer", "flush", "()V", &[target])?;
        }
        return Ok(());
    }
    let pending = match &mut *obj.borrow_mut() {
        Kind::Writer { path: Some(path), text, append, .. } => {
            let flushed = (path.clone(), std::mem::take(text), *append);
            *append = true;
            Some(flushed)
        }
        _ => None,
    };
    if let Some((path, text, append)) = pending {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(&path).map_err(|error| io_error(rt, &path, &error))?;
        file.write_all(text.as_bytes()).map_err(|error| io_error(rt, &path, &error))?;
    }
    Ok(())
}

pub fn path_method(owner: &str, name: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        ("java/nio/file/Paths" | "java/nio/file/Path", "get" | "of") => |rt, _, args| {
            let base = path_of(rt, &args[0])?;
            joined(base, &args[1..], rt).map(path_value)
        },
        (_, "resolve") => |rt, _, args| {
            if let Some((id, path)) = resource_of(&args[0]) {
                let more = path_of(rt, &args[1])?;
                return Ok(resource_value(id, &join_resource(&path, &more.display().to_string())));
            }
            let base = path_of(rt, &args[0])?;
            let more = path_of(rt, &args[1])?;
            Ok(path_value(base.join(more)))
        },
        (_, "resolveSibling") => |rt, _, args| {
            let base = path_of(rt, &args[0])?;
            let more = path_of(rt, &args[1])?;
            Ok(path_value(base.parent().map_or_else(|| more.clone(), |parent| parent.join(&more))))
        },
        (_, "getParent" | "getParentFile") => |rt, _, args| {
            if let Some((id, path)) = resource_of(&args[0]) {
                return Ok(resource_value(id, path.rsplit_once('/').map_or("", |(parent, _)| parent)));
            }
            let path = path_of(rt, &args[0])?;
            Ok(path.parent().filter(|parent| !parent.as_os_str().is_empty()).map_or_else(Value::null, |parent| path_value(parent.to_path_buf())))
        },
        (_, "getFileName") => |rt, _, args| {
            if let Some((_, path)) = resource_of(&args[0]) {
                return Ok(path_value(PathBuf::from(path.rsplit('/').next().unwrap_or_default())));
            }
            let path = path_of(rt, &args[0])?;
            Ok(path.file_name().map_or_else(Value::null, |name| path_value(PathBuf::from(name))))
        },
        (_, "getName") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            Ok(string(path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()))
        },
        (_, "toString" | "getPath") => |rt, _, args| match resource_of(&args[0]) {
            Some((_, path)) => Ok(string(format!("/{path}"))),
            None => Ok(string(path_of(rt, &args[0])?.display().to_string())),
        },
        (_, "toAbsolutePath" | "getAbsoluteFile" | "toRealPath" | "getCanonicalFile") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            Ok(path_value(std::path::absolute(&path).unwrap_or(path)))
        },
        (_, "getAbsolutePath" | "getCanonicalPath") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            Ok(string(std::path::absolute(&path).unwrap_or(path).display().to_string()))
        },
        (_, "normalize") => |rt, _, args| Ok(path_value(normalize(&path_of(rt, &args[0])?))),
        (_, "toFile" | "toPath") => |rt, _, args| Ok(path_value(path_of(rt, &args[0])?)),
        (_, "startsWith") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let prefix = path_of(rt, &args[1])?;
            Ok(boolean(path.starts_with(prefix)))
        },
        (_, "endsWith") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let suffix = path_of(rt, &args[1])?;
            Ok(boolean(path.ends_with(suffix)))
        },
        (_, "equals") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let other = match args[1].r() {
                Some(obj) if matches!(&*obj.borrow(), Kind::Path(_)) => Some(path_of(rt, &args[1])?),
                _ => None,
            };
            Ok(boolean(other.is_some_and(|other| other == path)))
        },
        (_, "hashCode") => |rt, _, args| Ok(Value::I(crate::jdk::string_hash(&path_of(rt, &args[0])?.display().to_string()))),
        (_, "exists") => |rt, _, args| exists(rt, &args[0]).map(boolean),
        (_, "isDirectory") => |rt, _, args| is_directory(rt, &args[0]).map(boolean),
        (_, "isFile") => |rt, _, args| is_file(rt, &args[0]).map(boolean),
        (_, "openStream") => |rt, _, args| match resource_text(rt, &args[0]) {
            Some(text) => text.map(reader),
            None => {
                let path = path_of(rt, &args[0])?;
                std::fs::read_to_string(&path).map(reader).map_err(|error| io_error(rt, &path, &error))
            }
        },
        (_, "toURI" | "toURL") => |_, _, args| Ok(args[0].clone()),
        (_, "createNewFile") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => Ok(boolean(true)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(boolean(false)),
                Err(error) => Err(io_error(rt, &path, &error)),
            }
        },
        (_, "canRead" | "canWrite") => |rt, _, args| Ok(boolean(path_of(rt, &args[0])?.exists())),
        (_, "lastModified") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let millis = std::fs::metadata(&path).ok().and_then(|metadata| metadata.modified().ok()).and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |time| time.as_millis() as i64);
            Ok(Value::J(millis))
        },
        (_, "renameTo") => |rt, _, args| {
            let from = path_of(rt, &args[0])?;
            let to = path_of(rt, &args[1])?;
            Ok(boolean(std::fs::rename(from, to).is_ok()))
        },
        (_, "mkdirs" | "mkdir") => |rt, _, args| Ok(boolean(std::fs::create_dir_all(path_of(rt, &args[0])?).is_ok())),
        (_, "delete") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            Ok(boolean(remove(&path).is_ok()))
        },
        (_, "length") => |rt, _, args| Ok(Value::J(std::fs::metadata(path_of(rt, &args[0])?).map_or(0, |metadata| metadata.len() as i64))),
        (_, "listFiles") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let mut entries: Vec<PathBuf> = std::fs::read_dir(&path).map(|entries| entries.flatten().map(|entry| entry.path()).collect()).unwrap_or_default();
            entries.sort();
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/io/File".to_owned(), entries.into_iter().map(|path| Some(Obj::new(Kind::Path(path)))).collect())))))
        },
        (_, "register") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/nio/file/WatchKey".to_owned())))),
        (_, "getFileSystem") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/nio/file/FileSystem".to_owned())))),
        (_, "isAbsolute") => |rt, _, args| Ok(boolean(path_of(rt, &args[0])?.is_absolute())),
        (_, "getNameCount") => |rt, _, args| Ok(Value::I(path_of(rt, &args[0])?.components().count() as i32)),
        (_, "relativize") => |rt, _, args| {
            let base = path_of(rt, &args[0])?;
            let other = path_of(rt, &args[1])?;
            Ok(path_value(other.strip_prefix(&base).map_or(other.clone(), std::path::Path::to_path_buf)))
        },
        (_, "compareTo") => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let other = path_of(rt, &args[1])?;
            Ok(Value::I(path.cmp(&other) as i32))
        },
        ("java/io/File", "<init>") => |rt, _, args| {
            let path = if args.len() > 2 { path_of(rt, &args[1])?.join(path_of(rt, &args[2])?) } else { path_of(rt, &args[1])? };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Path(path));
            }
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

pub fn files_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "exists" | "isReadable" => |rt, _, args| exists(rt, &args[0]).map(boolean),
        "notExists" => |rt, _, args| exists(rt, &args[0]).map(|found| boolean(!found)),
        "isDirectory" => |rt, _, args| is_directory(rt, &args[0]).map(boolean),
        "isRegularFile" => |rt, _, args| is_file(rt, &args[0]).map(boolean),
        "isWritable" => |rt, _, args| Ok(boolean(resource_of(&args[0]).is_none() && path_of(rt, &args[0])?.exists())),
        "createDirectories" | "createDirectory" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            std::fs::create_dir_all(&path).map_err(|error| io_error(rt, &path, &error))?;
            Ok(path_value(path))
        },
        // Temporary files and folders: in the given folder, or the system's; the name is prefix, a number, suffix.
        "createTempFile" | "createTempDirectory" => |rt, descriptor, args| {
            let in_folder = descriptor.starts_with("(Ljava/nio/file/Path;");
            let folder = if in_folder { path_of(rt, &args[0])? } else { std::env::temp_dir() };
            let rest = if in_folder { &args[1..] } else { args };
            let prefix = rest.first().and_then(Value::r).map(|text| crate::jdk::text_of(rt, &text)).unwrap_or_default();
            let directory = descriptor.ends_with(";)Ljava/nio/file/Path;") && !descriptor.contains("Ljava/lang/String;Ljava/lang/String;");
            let suffix = if directory { String::new() } else { rest.get(1).and_then(Value::r).map_or_else(|| ".tmp".to_owned(), |text| crate::jdk::text_of(rt, &text)) };
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos());
            for attempt in 0..1000u128 {
                let path = folder.join(format!("{prefix}{}{suffix}", (seed + attempt) % 10_000_000_000_000_000_000));
                let made = if directory { std::fs::create_dir(&path) } else { std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map(|_| ()) };
                match made {
                    Ok(()) => return Ok(path_value(path)),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(io_error(rt, &path, &error)),
                }
            }
            Err(rt.throwable("java/io/IOException", Some("could not create a temporary file".to_owned())))
        },
        "createFile" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|error| io_error(rt, &path, &error))?;
            Ok(path_value(path))
        },
        "readString" => |rt, _, args| {
            if let Some(text) = resource_text(rt, &args[0]) {
                return text.map(string);
            }
            let path = path_of(rt, &args[0])?;
            std::fs::read_to_string(&path).map(string).map_err(|error| io_error(rt, &path, &error))
        },
        "readAllBytes" => |rt, _, args| {
            let bytes = match resource_of(&args[0]) {
                Some((id, path)) => resource_bytes(rt, id, &path).map(<[u8]>::to_vec).ok_or_else(|| rt.throwable("java/nio/file/NoSuchFileException", Some(format!("/{path}"))))?,
                None => {
                    let path = path_of(rt, &args[0])?;
                    std::fs::read(&path).map_err(|error| io_error(rt, &path, &error))?
                }
            };
            Ok(Value::of(Obj::new(Kind::Array(Array::Byte(bytes.into_iter().map(|byte| byte as i8).collect())))))
        },
        "readAllLines" | "lines" => |rt, descriptor, args| {
            let text = match resource_text(rt, &args[0]) {
                Some(text) => text?,
                None => {
                    let path = path_of(rt, &args[0])?;
                    std::fs::read_to_string(&path).map_err(|error| io_error(rt, &path, &error))?
                }
            };
            let lines: Vec<Value> = text.lines().map(string).collect();
            Ok(if descriptor.ends_with("Stream;") { Value::of(Obj::new(Kind::Stream(lines))) } else { crate::jdk::new_list(lines) })
        },
        "writeString" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let text = args[1].r().map(|obj| crate::jdk::text_of(rt, &obj)).unwrap_or_default();
            std::fs::write(&path, text).map_err(|error| io_error(rt, &path, &error))?;
            Ok(path_value(path))
        },
        "write" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let obj = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let bytes: Vec<u8> = match &*obj.borrow() {
                Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                Kind::List(items) | Kind::Set(items) => {
                    let mut text = String::new();
                    for item in items {
                        if let Some(line) = item.r().and_then(|line| line.as_str()) {
                            text.push_str(&line);
                            text.push('\n');
                        }
                    }
                    text.into_bytes()
                }
                _ => Vec::new(),
            };
            std::fs::write(&path, bytes).map_err(|error| io_error(rt, &path, &error))?;
            Ok(path_value(path))
        },
        "delete" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            remove(&path).map_err(|error| io_error(rt, &path, &error))?;
            Ok(Value::Void)
        },
        "deleteIfExists" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            match remove(&path) {
                Ok(()) => Ok(boolean(true)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(boolean(false)),
                Err(error) => Err(io_error(rt, &path, &error)),
            }
        },
        "size" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            std::fs::metadata(&path).map(|metadata| Value::J(metadata.len() as i64)).map_err(|error| io_error(rt, &path, &error))
        },
        "move" => |rt, _, args| {
            let from = path_of(rt, &args[0])?;
            let to = path_of(rt, &args[1])?;
            std::fs::rename(&from, &to).map_err(|error| io_error(rt, &from, &error))?;
            Ok(path_value(to))
        },
        "copy" => |rt, descriptor, args| {
            if descriptor.starts_with("(Ljava/io/InputStream;Ljava/nio/file/Path;") {
                // copy(InputStream, Path, options): the stream's remaining content becomes the file.
                let text = crate::bytes::take_rest(rt, &args[0])?;
                let path = path_of(rt, &args[1])?;
                let replace = format!("{:?}", &args[2..]).contains("REPLACE_EXISTING");
                if path.exists() && !replace {
                    return Err(rt.throwable("java/nio/file/FileAlreadyExistsException", Some(path.display().to_string())));
                }
                std::fs::write(&path, &text).map_err(|error| io_error(rt, &path, &error))?;
                return Ok(Value::J(text.len() as i64));
            }
            if descriptor.starts_with("(Ljava/nio/file/Path;Ljava/io/OutputStream;)") {
                let data = match resource_of(&args[0]) {
                    Some((id, path)) => resource_bytes(rt, id, &path).map(<[u8]>::to_vec).ok_or_else(|| rt.throwable("java/nio/file/NoSuchFileException", Some(format!("/{path}"))))?,
                    None => {
                        let path = path_of(rt, &args[0])?;
                        std::fs::read(&path).map_err(|error| io_error(rt, &path, &error))?
                    }
                };
                crate::bytes::write_all(rt, &args[1], &data)?;
                return Ok(Value::J(data.len() as i64));
            }
            let to = path_of(rt, &args[1])?;
            if let Some(text) = resource_text(rt, &args[0]) {
                std::fs::write(&to, text?).map_err(|error| io_error(rt, &to, &error))?;
                return Ok(path_value(to));
            }
            let from = path_of(rt, &args[0])?;
            std::fs::copy(&from, &to).map_err(|error| io_error(rt, &from, &error))?;
            Ok(path_value(to))
        },
        "list" | "walk" => |rt, descriptor, args| {
            if let Some((id, path)) = resource_of(&args[0]) {
                let deep = descriptor.contains("I[Ljava/nio/file/FileVisitOption;") || descriptor.contains("[Ljava/nio/file/FileVisitOption;)");
                return Ok(Value::of(Obj::new(Kind::Stream(resource_children(rt, id, &path, deep)))));
            }
            let path = path_of(rt, &args[0])?;
            let mut entries: Vec<PathBuf> = std::fs::read_dir(&path).map_err(|error| io_error(rt, &path, &error))?.flatten().map(|entry| entry.path()).collect();
            entries.sort();
            Ok(Value::of(Obj::new(Kind::Stream(entries.into_iter().map(path_value).collect()))))
        },
        "newBufferedReader" => |rt, _, args| {
            if let Some(text) = resource_text(rt, &args[0]) {
                return text.map(reader);
            }
            let path = path_of(rt, &args[0])?;
            std::fs::read_to_string(&path).map(reader).map_err(|error| io_error(rt, &path, &error))
        },
        "newInputStream" => |rt, _, args| {
            if let Some((id, path)) = resource_of(&args[0]) {
                return match resource_bytes(rt, id, &path) {
                    Some(bytes) => Ok(crate::bytes::input(bytes.to_vec())),
                    None => Err(rt.throwable("java/nio/file/NoSuchFileException", Some(format!("/{path}")))),
                };
            }
            let path = path_of(rt, &args[0])?;
            std::fs::read(&path).map(crate::bytes::input).map_err(|error| io_error(rt, &path, &error))
        },
        "newBufferedWriter" | "newOutputStream" => |rt, descriptor, args| {
            let path = path_of(rt, &args[0])?;
            let append = descriptor.contains("OpenOption") && args.len() > 1 && format!("{:?}", args.last()).contains("APPEND");
            if descriptor.ends_with("OutputStream;") {
                // Opening truncates the file now, as Java does, unless appending.
                if !append {
                    std::fs::write(&path, b"").map_err(|error| io_error(rt, &path, &error))?;
                }
                return Ok(crate::bytes::output(Some(path), true));
            }
            Ok(writer(Some(path), append))
        },
        "getLastModifiedTime" => |rt, _, args| {
            let path = path_of(rt, &args[0])?;
            let metadata = std::fs::metadata(&path).map_err(|error| io_error(rt, &path, &error))?;
            Ok(file_time(metadata.modified().ok()))
        },
        "readAttributes" => |rt, _, args| {
            // BasicFileAttributes: answered from the file itself when asked (the path stands in for them).
            let path = path_of(rt, &args[0])?;
            std::fs::metadata(&path).map_err(|error| io_error(rt, &path, &error))?;
            Ok(Value::of(Obj::new(Kind::Attributes(path))))
        },
        "isSameFile" => |rt, _, args| {
            let left = std::fs::canonicalize(path_of(rt, &args[0])?).ok();
            let right = std::fs::canonicalize(path_of(rt, &args[1])?).ok();
            Ok(boolean(left.is_some() && left == right))
        },
        "isHidden" => |rt, _, args| Ok(boolean(path_of(rt, &args[0])?.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.')))),
        "isSymbolicLink" => |rt, _, args| Ok(boolean(std::fs::symlink_metadata(path_of(rt, &args[0])?).is_ok_and(|metadata| metadata.file_type().is_symlink()))),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

fn exists(rt: &mut Rt<'_>, value: &Value) -> JResult<bool> {
    match resource_of(value) {
        Some((id, path)) => Ok(resource_bytes(rt, id, &path).is_some() || resource_is_directory(rt, id, &path)),
        None => Ok(path_of(rt, value)?.exists()),
    }
}

fn is_directory(rt: &mut Rt<'_>, value: &Value) -> JResult<bool> {
    match resource_of(value) {
        Some((id, path)) => Ok(resource_is_directory(rt, id, &path)),
        None => Ok(path_of(rt, value)?.is_dir()),
    }
}

fn is_file(rt: &mut Rt<'_>, value: &Value) -> JResult<bool> {
    match resource_of(value) {
        Some((id, path)) => Ok(resource_bytes(rt, id, &path).is_some()),
        None => Ok(path_of(rt, value)?.is_file()),
    }
}

fn reader_state(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    args[0].r().ok_or_else(|| rt.null_pointer())
}

/// `Reader`, `BufferedReader`, `StringReader`, `InputStreamReader` and input streams over text.
pub fn reader_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "(Ljava/lang/String;)V") => |_, _, args| {
            let text = arg_str(args, 1).unwrap_or_default();
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Reader { text: text.encode_utf16().collect(), at: 0, mark: 0 });
            }
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, _, args| {
            // Wrapping another reader or stream shares its text; a file or path reads the file.
            let inner = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let is_instance = matches!(&*inner.borrow(), Kind::Instance { .. });
            if is_instance {
                // A mod's own reader: everything it has left, through its read().
                let mut text = Vec::new();
                loop {
                    let unit = rt.invoke(crate::rt::Call::Virtual, "java/io/Reader", "read", "()I", &[args[1].clone()])?.i();
                    if unit < 0 {
                        break;
                    }
                    text.push(unit as u16);
                }
                if let Some(obj) = args[0].r() {
                    obj.replace(Kind::Reader { text, at: 0, mark: 0 });
                }
                return Ok(Value::Void);
            }
            if matches!(&*inner.borrow(), Kind::InBytes { .. }) {
                // InputStreamReader over bytes: the stream's rest, decoded (UTF-8 unless the charset says otherwise).
                let latin = args.get(2).and_then(Value::r).is_some_and(|charset| crate::jdk::text_of(rt, &charset).to_ascii_uppercase().contains("8859"));
                let bytes = crate::bytes::take_rest(rt, &args[1])?;
                let text: Vec<u16> = if latin { bytes.iter().map(|byte| u16::from(*byte)).collect() } else { String::from_utf8_lossy(&bytes).encode_utf16().collect() };
                if let Some(obj) = args[0].r() {
                    obj.replace(Kind::Reader { text, at: 0, mark: 0 });
                }
                return Ok(Value::Void);
            }
            let wrapped = match &*inner.borrow() {
                Kind::Reader { text, at, .. } => Some(Kind::Reader { text: text.clone(), at: *at, mark: 0 }),
                Kind::Path(_) | Kind::Str(_) => None,
                _ => Some(Kind::Reader { text: Vec::new(), at: 0, mark: 0 }),
            };
            let kind = match wrapped {
                Some(kind) => kind,
                None => {
                    let path = path_of(rt, &args[1])?;
                    let text = std::fs::read_to_string(&path).map_err(|error| io_error(rt, &path, &error))?;
                    Kind::Reader { text: text.encode_utf16().collect(), at: 0, mark: 0 }
                }
            };
            if let Some(obj) = args[0].r() {
                obj.replace(kind);
            }
            Ok(Value::Void)
        },
        ("read", "()I") => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let next = match &mut *obj.borrow_mut() {
                Kind::Reader { text, at, .. } => {
                    let unit = text.get(*at).map_or(-1, |unit| i32::from(*unit));
                    *at += usize::from(unit >= 0);
                    unit
                }
                _ => -1,
            };
            Ok(Value::I(next))
        },
        ("read", "(Ljava/nio/CharBuffer;)I") => |rt, _, args| {
            // As many characters as the buffer has room for, put at its position.
            let obj = reader_state(rt, args)?;
            let buffer = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let room = match &*buffer.borrow() {
                Kind::CharBuf { position, limit, .. } => limit - position,
                _ => return Err(rt.throwable("java/lang/ClassCastException", Some("not a CharBuffer".to_owned()))),
            };
            let chunk: Vec<u16> = match &mut *obj.borrow_mut() {
                Kind::Reader { text, at, .. } => {
                    let end = (*at + room).min(text.len());
                    let chunk = text[*at..end].to_vec();
                    *at = end;
                    chunk
                }
                _ => Vec::new(),
            };
            if chunk.is_empty() && room > 0 {
                return Ok(Value::I(-1));
            }
            if let Kind::CharBuf { data, position, .. } = &mut *buffer.borrow_mut() {
                data[*position..*position + chunk.len()].copy_from_slice(&chunk);
                *position += chunk.len();
            }
            Ok(Value::I(chunk.len() as i32))
        },
        ("read", "([CII)I") => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let target = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let (offset, length) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
            let chunk: Vec<u16> = match &mut *obj.borrow_mut() {
                Kind::Reader { text, at, .. } => {
                    let end = (*at + length).min(text.len());
                    let chunk = text[*at..end].to_vec();
                    *at = end;
                    chunk
                }
                _ => Vec::new(),
            };
            if chunk.is_empty() {
                return Ok(Value::I(-1));
            }
            if let Kind::Array(Array::Char(units)) = &mut *target.borrow_mut() {
                for (index, unit) in chunk.iter().enumerate() {
                    if let Some(slot) = units.get_mut(offset + index) {
                        *slot = *unit;
                    }
                }
            }
            Ok(Value::I(chunk.len() as i32))
        },
        ("readLine", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let line = match &mut *obj.borrow_mut() {
                Kind::Reader { text, at, .. } if *at < text.len() => {
                    let rest = &text[*at..];
                    let end = rest.iter().position(|unit| *unit == u16::from(b'\n')).unwrap_or(rest.len());
                    let mut line = String::from_utf16_lossy(&rest[..end]);
                    if line.ends_with('\r') {
                        line.pop();
                    }
                    *at += (end + 1).min(rest.len());
                    Some(line)
                }
                _ => None,
            };
            Ok(line.map_or_else(Value::null, string))
        },
        ("lines", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let text = match &*obj.borrow() {
                Kind::Reader { text, at, .. } => String::from_utf16_lossy(&text[*at..]),
                _ => String::new(),
            };
            Ok(Value::of(Obj::new(Kind::Stream(text.lines().map(string).collect()))))
        },
        ("ready", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            Ok(boolean(matches!(&*obj.borrow(), Kind::Reader { text, at, .. } if *at < text.len())))
        },
        ("readAllBytes", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let text = match &*obj.borrow() {
                Kind::Reader { text, at, .. } => String::from_utf16_lossy(&text[*at..]),
                _ => String::new(),
            };
            Ok(Value::of(Obj::new(Kind::Array(Array::Byte(text.into_bytes().into_iter().map(|byte| byte as i8).collect())))))
        },
        ("transferTo", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            let rest = match &mut *obj.borrow_mut() {
                Kind::Reader { text, at, .. } => {
                    let rest = String::from_utf16_lossy(&text[*at..]);
                    *at = text.len();
                    rest
                }
                _ => String::new(),
            };
            let count = rest.encode_utf16().count();
            let target = args.get(1).cloned().unwrap_or_default();
            rt.invoke(crate::rt::Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[target, string(&rest)])?;
            Ok(Value::J(count as i64))
        },
        ("close", _) => |_, _, _| Ok(Value::Void),
        ("mark", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            if let Kind::Reader { at, mark, .. } = &mut *obj.borrow_mut() {
                *mark = *at;
            }
            Ok(Value::Void)
        },
        ("reset", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            if let Kind::Reader { at, mark, .. } = &mut *obj.borrow_mut() {
                *at = *mark;
            }
            Ok(Value::Void)
        },
        ("markSupported", _) => |_, _, _| Ok(boolean(true)),
        _ => return None,
    };
    Some(native)
}

/// `Writer`, `BufferedWriter`, `FileWriter`, `StringWriter`, `PrintWriter` and output streams: text collects in
/// memory and reaches the file on `flush` or `close`.
pub fn writer_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "()V") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Writer { path: None, text: String::new(), append: false, inner: None });
            }
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, descriptor, args| {
            let kind = match args[1].r() {
                Some(inner) => {
                    // Another writer or stream, the JDK's or a mod's own, is wrapped; anything else names a file.
                    let wraps = matches!(&*inner.borrow(), Kind::Writer { .. } | Kind::Instance { .. } | Kind::OutBytes { .. });
                    if wraps {
                        Kind::Writer { path: None, text: String::new(), append: false, inner: Some(inner) }
                    } else {
                        Kind::Writer { path: Some(path_of(rt, &args[1])?), text: String::new(), append: descriptor.contains("Z)") && args.last().is_some_and(Value::z), inner: None }
                    }
                }
                None => return Err(rt.null_pointer()),
            };
            if let Some(obj) = args[0].r() {
                obj.replace(kind);
            }
            Ok(Value::Void)
        },
        ("write" | "append", _) => |rt, descriptor, args| put(rt, descriptor, args, true, false),
        ("print", _) => |rt, descriptor, args| put(rt, descriptor, args, false, false),
        ("println", _) => |rt, descriptor, args| put(rt, descriptor, args, false, true),
        ("newLine", _) => |rt, _, args| {
            let obj = innermost(&reader_state(rt, args)?);
            if let Kind::Writer { text, .. } = &mut *obj.borrow_mut() {
                text.push('\n');
            }
            Ok(Value::Void)
        },
        ("flush", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            flush(rt, &obj)?;
            Ok(Value::Void)
        },
        ("close", _) => |rt, _, args| {
            let obj = reader_state(rt, args)?;
            pass_on(rt, &obj, false)?;
            if let Some(target) = foreign(&obj) {
                let owner = if matches!(&*target.borrow(), Kind::OutBytes { .. }) { "java/io/OutputStream" } else { "java/io/Writer" };
                rt.invoke(crate::rt::Call::Virtual, owner, "close", "()V", &[Value::of(target)])?;
            }
            Ok(Value::Void)
        },
        ("toString" | "getBuffer", _) => |rt, _, args| {
            let obj = innermost(&reader_state(rt, args)?);
            let text = match &*obj.borrow() {
                Kind::Writer { text, .. } => text.clone(),
                _ => String::new(),
            };
            Ok(string(text))
        },
        _ => return None,
    };
    let _ = owner;
    Some(native)
}

/// Writes one argument: `write(int)` and `append(char)` take a character, `print` and `println` print the value.
fn put(rt: &mut Rt<'_>, descriptor: &str, args: &[Value], as_char: bool, newline: bool) -> JResult<Value> {
            let obj = reader_state(rt, args)?;
            let mut text = match args.get(1) {
                Some(value) => match value.r() {
                    Some(arg) => match &*arg.borrow() {
                        Kind::Array(Array::Char(units)) => {
                            let (offset, length) = if args.len() > 3 { (args[2].i().max(0) as usize, args[3].i().max(0) as usize) } else { (0, units.len()) };
                            String::from_utf16_lossy(&units[offset.min(units.len())..(offset + length).min(units.len())])
                        }
                        Kind::Array(Array::Byte(bytes)) => String::from_utf8_lossy(&bytes.iter().map(|byte| *byte as u8).collect::<Vec<u8>>()).into_owned(),
                        _ => String::new(),
                    },
                    None => String::new(),
                },
                None => String::new(),
            };
            if text.is_empty() && let Some(value) = args.get(1) {
                let kind = crate::descriptor::parameters(descriptor).first().map_or(b'L', |parameter| parameter.as_bytes()[0]);
                let kind = if as_char && descriptor.starts_with("(I)") { b'C' } else { kind };
                if value.r().is_none_or(|arg| !matches!(&*arg.borrow(), Kind::Array(_))) {
                    text = rt.stringify(kind, value)?;
                }
            }
            // write(String, int, int) and append(CharSequence, int, int): a part of the text.
            if args.len() > 3 && (descriptor.starts_with("(Ljava/lang/String;II)") || descriptor.starts_with("(Ljava/lang/CharSequence;II)")) {
                let units: Vec<u16> = text.encode_utf16().collect();
                let (first, second) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
                // write takes an offset and a length, append a start and an end.
                let (start, end) = if name_is_append(descriptor) { (first, second) } else { (first, first + second) };
                text = String::from_utf16_lossy(&units[start.min(units.len())..end.min(units.len())]);
            }
            if newline {
                text.push('\n');
            }
            let target = innermost(&obj);
            if let Kind::Writer { text: buffer, .. } = &mut *target.borrow_mut() {
                buffer.push_str(&text);
            }
            Ok(if descriptor.ends_with(")V") { Value::Void } else { args[0].clone() })
        }

/// append(CharSequence, int, int) returns its writer; write(String, int, int) returns nothing.
fn name_is_append(descriptor: &str) -> bool {
    !descriptor.ends_with(")V")
}

fn buffer_of(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    if !matches!(&*obj.borrow(), Kind::CharBuf { .. }) {
        return Err(rt.throwable("java/lang/ClassCastException", Some("not a CharBuffer".to_owned())));
    }
    Ok(obj)
}

fn buffer_state(rt: &Rt<'_>, args: &[Value]) -> JResult<(usize, usize, usize)> {
    let obj = buffer_of(rt, args)?;
    let state = match &*obj.borrow() {
        Kind::CharBuf { data, position, limit } => (data.len(), *position, *limit),
        _ => (0, 0, 0),
    };
    Ok(state)
}

/// `java.nio.CharBuffer` (and `Buffer`'s position and limit).
pub fn char_buffer_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("allocate", _) => |rt, _, args| {
            let capacity = usize::try_from(args[0].i()).map_err(|_| rt.throwable("java/lang/IllegalArgumentException", Some(format!("capacity < 0: ({} < 0)", args[0].i()))))?;
            Ok(Value::of(Obj::new(Kind::CharBuf { data: vec![0; capacity], position: 0, limit: capacity })))
        },
        ("wrap", _) => |rt, _, args| {
            let data: Vec<u16> = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Char(units)) => units.clone(),
                    _ => crate::jdk::text_of(rt, &obj).encode_utf16().collect(),
                },
                None => return Err(rt.null_pointer()),
            };
            let limit = data.len();
            Ok(Value::of(Obj::new(Kind::CharBuf { data, position: 0, limit })))
        },
        ("capacity", _) => |rt, _, args| Ok(Value::I(buffer_state(rt, args)?.0 as i32)),
        ("position", "()I") => |rt, _, args| Ok(Value::I(buffer_state(rt, args)?.1 as i32)),
        ("limit", "()I") => |rt, _, args| Ok(Value::I(buffer_state(rt, args)?.2 as i32)),
        ("remaining" | "length", _) => |rt, _, args| {
            let (_, position, limit) = buffer_state(rt, args)?;
            Ok(Value::I((limit - position) as i32))
        },
        ("hasRemaining", _) => |rt, _, args| {
            let (_, position, limit) = buffer_state(rt, args)?;
            Ok(boolean(position < limit))
        },
        ("isEmpty", _) => |rt, _, args| {
            let (_, position, limit) = buffer_state(rt, args)?;
            Ok(boolean(position == limit))
        },
        ("position", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            if let Kind::CharBuf { position, limit, .. } = &mut *obj.borrow_mut() {
                *position = (args[1].i().max(0) as usize).min(*limit);
            }
            Ok(args[0].clone())
        },
        ("limit", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            if let Kind::CharBuf { data, position, limit } = &mut *obj.borrow_mut() {
                *limit = (args[1].i().max(0) as usize).min(data.len());
                *position = (*position).min(*limit);
            }
            Ok(args[0].clone())
        },
        ("flip", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            if let Kind::CharBuf { position, limit, .. } = &mut *obj.borrow_mut() {
                *limit = *position;
                *position = 0;
            }
            Ok(args[0].clone())
        },
        ("clear", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            if let Kind::CharBuf { data, position, limit } = &mut *obj.borrow_mut() {
                *position = 0;
                *limit = data.len();
            }
            Ok(args[0].clone())
        },
        ("rewind", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            if let Kind::CharBuf { position, .. } = &mut *obj.borrow_mut() {
                *position = 0;
            }
            Ok(args[0].clone())
        },
        ("get", "()C") => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            let unit = match &mut *obj.borrow_mut() {
                Kind::CharBuf { data, position, limit } if *position < *limit => {
                    *position += 1;
                    Some(data[*position - 1])
                }
                _ => None,
            };
            unit.map(|unit| Value::I(i32::from(unit))).ok_or_else(|| rt.throwable("java/nio/BufferUnderflowException", None))
        },
        ("get", "(I)C") => |rt, _, args| buffer_char(rt, args, false),
        ("charAt", "(I)C") => |rt, _, args| buffer_char(rt, args, true),
        ("put", "(C)Ljava/nio/CharBuffer;") => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            let stored = match &mut *obj.borrow_mut() {
                Kind::CharBuf { data, position, limit } if *position < *limit => {
                    data[*position] = args[1].i() as u16;
                    *position += 1;
                    true
                }
                _ => false,
            };
            if stored { Ok(args[0].clone()) } else { Err(rt.throwable("java/nio/BufferOverflowException", None)) }
        },
        ("put" | "append", _) => |rt, _, args| {
            let text: Vec<u16> = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Char(units)) => units.clone(),
                    _ => crate::jdk::text_of(rt, &obj).encode_utf16().collect(),
                },
                None => "null".encode_utf16().collect(),
            };
            let obj = buffer_of(rt, args)?;
            let stored = match &mut *obj.borrow_mut() {
                Kind::CharBuf { data, position, limit } if *position + text.len() <= *limit => {
                    data[*position..*position + text.len()].copy_from_slice(&text);
                    *position += text.len();
                    true
                }
                _ => false,
            };
            if stored { Ok(args[0].clone()) } else { Err(rt.throwable("java/nio/BufferOverflowException", None)) }
        },
        ("toString", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            let text = crate::jdk::text_of(rt, &obj);
            Ok(string(&text))
        },
        ("array", _) => |rt, _, args| {
            let obj = buffer_of(rt, args)?;
            let data = match &*obj.borrow() {
                Kind::CharBuf { data, .. } => data.clone(),
                _ => Vec::new(),
            };
            Ok(Value::of(Obj::new(Kind::Array(Array::Char(data)))))
        },
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

/// `charAt` reads relative to the position; `get(int)` is absolute.
fn buffer_char(rt: &mut Rt<'_>, args: &[Value], relative: bool) -> JResult<Value> {
    let obj = buffer_of(rt, args)?;
    let unit = match &*obj.borrow() {
        Kind::CharBuf { data, position, limit } => usize::try_from(args[1].i()).ok().map(|index| index + if relative { *position } else { 0 }).filter(|index| *index < *limit).map(|index| data[index]),
        _ => None,
    };
    unit.map(|unit| Value::I(i32::from(unit))).ok_or_else(|| rt.throwable("java/lang/IndexOutOfBoundsException", None))
}
