use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

pub struct Vanilla {
    pub version: String,
    pub server_url: String,
    pub server_sha1: String,
    pub game_sha256: String,
    dir: PathBuf,
    cache: PathBuf,
}

impl Vanilla {
    pub fn locate(start: &Path) -> Vanilla {
        let root = start
            .ancestors()
            .find(|dir| dir.join("vanilla.toml").is_file())
            .unwrap_or_else(|| panic!("no vanilla.toml above {}", start.display()));
        let config_path = root.join("vanilla.toml");
        let config: toml::Table = fs::read_to_string(&config_path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", config_path.display()))
            .parse()
            .unwrap_or_else(|error| panic!("invalid {}: {error}", config_path.display()));
        let text = |key: &str| {
            config
                .get(key)
                .and_then(toml::Value::as_str)
                .unwrap_or_else(|| panic!("{} has no {key}", config_path.display()))
                .to_owned()
        };
        let version = text("version");
        let cache = root.join(".vanilla");
        let dir = cache.join(&version);
        assert!(
            dir.join("generated").is_dir() && dir.join("bundle").is_dir(),
            "vanilla {version} is missing in {}: run tools/vanilla.sh",
            dir.display()
        );
        Vanilla {
            version,
            server_url: text("server_url"),
            server_sha1: text("server_sha1"),
            game_sha256: text("game_sha256"),
            dir,
            cache,
        }
    }

    pub fn for_build_script(start: &Path) -> Vanilla {
        let vanilla = Vanilla::locate(start);
        println!("cargo::rerun-if-changed={}", vanilla.repository().join("vanilla.toml").display());
        println!("cargo::rerun-if-changed={}", vanilla.game_jar().display());
        vanilla
    }

    /// For a modded build, the calcite-modrun binary that runs the extractors on the converted game with the mods
    /// loaded: `CALCITE_MODDED` names it (scripts/mods.sh sets it). Without it the extractors run on the JVM against
    /// vanilla, and the generated tables hold vanilla's blocks only.
    pub fn modded() -> Option<PathBuf> {
        println!("cargo::rerun-if-env-changed=CALCITE_MODDED");
        let runner = PathBuf::from(std::env::var_os("CALCITE_MODDED").filter(|value| !value.is_empty())?);
        assert!(runner.is_file(), "CALCITE_MODDED names {}, which is not a file", runner.display());
        println!("cargo::rerun-if-changed={}", runner.display());
        Some(runner)
    }

    /// Runs one Java extractor source with its arguments in `dir`: on the JVM, or converted for a modded build (see
    /// `modded`).
    pub fn run_extractor(&self, source: &Path, args: &[&OsStr], dir: &Path) -> ExitStatus {
        let mut command = match Vanilla::modded() {
            Some(runner) => {
                let mut command = Command::new(runner);
                command.arg("extract").arg(source).arg(args.len().to_string());
                command
            }
            None => {
                let classpath = std::env::join_paths(self.classpath()).expect("classpath entries contain a separator");
                let mut command = Command::new(self.java());
                command.arg("-cp").arg(classpath).arg(source);
                command
            }
        };
        command
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap_or_else(|error| panic!("cannot start the extractor {}: {error}", source.display()))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn repository(&self) -> &Path {
        self.cache.parent().expect("the vanilla cache sits in the repository")
    }

    pub fn reports(&self) -> PathBuf {
        self.dir.join("generated/reports")
    }

    pub fn resources(&self) -> PathBuf {
        self.dir.join("src")
    }

    pub fn game_jar(&self) -> PathBuf {
        self.dir.join(format!("bundle/META-INF/versions/{0}/server-{0}.jar", self.version))
    }

    pub fn classpath(&self) -> Vec<PathBuf> {
        let bundle = self.dir.join("bundle/META-INF");
        let mut paths = vec![self.game_jar()];
        let mut libraries = Vec::new();
        collect_jars(&bundle.join("libraries"), &mut libraries);
        libraries.sort();
        paths.extend(libraries);
        paths
    }

    pub fn java(&self) -> PathBuf {
        fs::read_dir(&self.cache)
            .unwrap_or_else(|error| panic!("cannot list {}: {error}", self.cache.display()))
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("jdk-"))
            .map(|entry| entry.path().join("bin").join(format!("java{}", std::env::consts::EXE_SUFFIX)))
            .find(|java| java.is_file())
            .unwrap_or_else(|| panic!("no JDK in {}: run tools/vanilla.sh", self.cache.display()))
    }
}

fn collect_jars(dir: &Path, jars: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| panic!("cannot list {}: {error}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| panic!("cannot list {}: {error}", dir.display()))
            .path();
        if path.is_dir() {
            collect_jars(&path, jars);
        } else if path.extension().is_some_and(|extension| extension == "jar") {
            jars.push(path);
        }
    }
}
