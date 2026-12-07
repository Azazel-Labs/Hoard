use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum StorageKind {
    Local,
    S3,
}

/// What to do with Unreal packages after ingest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum UnrealConvert {
    /// Leave .uasset files as they are (convert from the portal or API on demand).
    Off,
    /// Convert what can be converted to common formats, and keep the original package alongside.
    Keep,
    /// Convert, then discard the original package once its content is out.
    Replace,
}

/// Hoard asset server. Every flag can also be set with the matching `HOARD_*` environment variable.
///
/// The fields marked `skip` aren't flags: they are the built-in defaults of settings changed in the portal's
/// Settings (and saved in the database), kept here so there is one place that says what they start as.
#[derive(Debug, Clone, Parser)]
#[command(version = hoard_core::VERSION, about)]
#[expect(clippy::struct_excessive_bools, reason = "each bool is an independent command-line switch")]
pub struct Config {
    /// Address to listen on.
    #[arg(long, env = "HOARD_LISTEN", default_value = "127.0.0.1:4627")]
    pub(crate) listen: SocketAddr,

    /// The database (with Settings), its backups and the HTTPS certificates: small, and the one to back up.
    #[arg(long, env = "HOARD_DATA_DIR", default_value = "./hoard-data")]
    pub(crate) data_dir: PathBuf,

    /// Where the first-run setup suggests putting your library (`/library` in the container image). Library
    /// locations are added in the portal; this is only the suggestion, and where an install from before them kept
    /// its files.
    #[arg(long, env = "HOARD_FILES_DIR")]
    pub(crate) files_dir: Option<PathBuf>,

    /// Thumbnails and previews, uploads in progress, scratch space for conversions, and the Blender and ffmpeg
    /// that Hoard downloads (default `<data-dir>`). Fast local disk is best; re-analyzing a pack remakes its
    /// thumbnails if this is lost.
    #[arg(long, env = "HOARD_CACHE_DIR")]
    pub(crate) cache_dir: Option<PathBuf>,

    /// Built web portal to serve at `/` (the `web/dist` folder). Skipped if it doesn't exist.
    #[arg(long, env = "HOARD_WEB_DIR", default_value = "./web/dist")]
    pub(crate) web_dir: PathBuf,

    /// A code that whoever makes the first account has to give. Without it, the first person to open a new server
    /// makes its admin account.
    #[arg(long, env = "HOARD_SETUP_CODE", hide_env_values = true)]
    pub(crate) setup_code: Option<String>,

    /// Give this account a new random password, print it, and exit (the server isn't started). For a forgotten
    /// password: `docker compose exec hoard hoardd --reset-password <name>`.
    #[arg(long, value_name = "NAME")]
    pub(crate) reset_password: Option<String>,

    /// Turn HTTPS off, and exit (the server isn't started). For when a certificate locks you out: start Hoard again
    /// and set HTTPS up in Settings. In Docker: `docker compose exec hoard hoardd --https-off`, then restart.
    #[arg(long)]
    pub(crate) https_off: bool,

    /// Check GitHub once a day for a newer Hoard release and say so in the portal. Sends nothing but the request
    /// (with a `hoard/<version>` user agent).
    #[arg(skip = true)]
    pub(crate) update_check: bool,

    /// Max size of one upload request, in MiB.
    #[arg(skip = 16 * 1024_u64)]
    pub(crate) max_upload_mb: u64,

    /// Max bytes an archive may expand to, in MiB (zip-bomb guard).
    #[arg(skip = 64 * 1024_u64)]
    pub(crate) max_expand_mb: u64,

    /// Render thumbnails for glTF/GLB/OBJ models with the built-in wgpu renderer. Uses a GPU when there is
    /// one, otherwise Mesa's lavapipe (software Vulkan, `mesa-vulkan-drivers` on Debian/Ubuntu).
    #[arg(skip = true)]
    pub(crate) render: bool,

    /// Blender, for converting .blend/.fbx/.dae/.usd/.ply/.stl/.3ds models to .glb in the background (stored next to
    /// the original), which gives them thumbnails and a browser preview: `auto` uses an installed Blender, otherwise
    /// downloads Blender 4.5 LTS into `<data dir>/tools` (Docker only); a path uses that binary; `off`
    /// never runs it.
    #[arg(skip = String::from("off"))]
    pub(crate) blender: String,

    /// Unreal Editor installation: off, auto (Linux x86-64 image), or a native editor path.
    #[arg(skip = String::from("off"))]
    pub(crate) unreal: String,

    /// Unreal version or Epic development image to download when enabled in Settings.
    #[arg(long, env = "HOARD_UNREAL_IMAGE", default_value = crate::unreal_editor::DEFAULT_IMAGE)]
    pub(crate) unreal_image: String,

    /// The GitHub OAuth app (its client ID) that "Sign in with GitHub" connects through for Unreal Editor downloads,
    /// by GitHub's device flow. Empty: only a token typed in by hand.
    #[arg(long, env = "HOARD_GITHUB_CLIENT_ID", default_value = crate::unreal_editor::GITHUB_CLIENT_ID)]
    pub(crate) github_client_id: String,

    /// Convert Unreal packages to common formats after ingest: textures to PNG/EXR, sounds to WAV, materials to
    /// JSON, all with Hoard's own reader. Meshes and animations wait for `hoard unreal-worker` (Unreal Editor).
    #[arg(skip = UnrealConvert::Keep)]
    pub(crate) unreal_convert: UnrealConvert,

    /// General MIDI SoundFont (`.sf2`) for rendering MIDI previews and downloads. Without one, common system paths
    /// are tried (`/usr/share/sounds/sf2/…`), then a simple built-in synthesizer is used.
    #[arg(skip)]
    pub(crate) soundfont: Option<PathBuf>,

    /// ffmpeg, for MP3/OGG/Opus encoding and for reading audio Hoard can't decode itself (AAC/M4A, WMA, …):
    /// `auto` uses a system ffmpeg that has LAME, libopus and libvorbis, otherwise downloads a static build into
    /// `<data dir>/tools` in the background; a path uses that binary; `off` never runs ffmpeg.
    #[arg(skip = String::from("auto"))]
    pub(crate) ffmpeg: String,

    /// Public base URL of this server (e.g. `https://hoard.example.com`), used for absolute links handed to
    /// MCP clients. Defaults to the request's Host header.
    #[arg(skip)]
    pub(crate) public_url: Option<String>,

    /// Background job workers.
    #[arg(skip = 2_usize)]
    pub(crate) workers: usize,

    /// Where the first-run setup suggests the library goes: `local` (a folder) or `s3` (`s3://<HOARD_S3_BUCKET>`).
    /// Libraries are set up in the portal, where a managed location can be a folder or an `s3://bucket` (any
    /// S3-compatible server, e.g. Garage or `RustFS` on a home NAS, reached with the settings below).
    #[arg(long, env = "HOARD_STORAGE", value_enum, default_value_t = StorageKind::Local)]
    pub(crate) storage: StorageKind,

    /// S3 endpoint, e.g. `http://nas.tailnet-name.ts.net:3900`. Omit for AWS itself.
    #[arg(long, env = "HOARD_S3_ENDPOINT")]
    pub(crate) s3_endpoint: Option<String>,

    #[arg(long, env = "HOARD_S3_BUCKET")]
    pub(crate) s3_bucket: Option<String>,

    /// Garage uses `garage` by default; most others accept anything.
    #[arg(long, env = "HOARD_S3_REGION", default_value = "us-east-1")]
    pub(crate) s3_region: String,

    #[arg(long, env = "HOARD_S3_ACCESS_KEY", hide_env_values = true)]
    pub(crate) s3_access_key: Option<String>,

    #[arg(long, env = "HOARD_S3_SECRET_KEY", hide_env_values = true)]
    pub(crate) s3_secret_key: Option<String>,

    /// Extra headers on every storage request, `Name=value`, comma-separated in the env var. Use this when the
    /// NAS's S3 endpoint sits behind Cloudflare Access:
    /// `HOARD_S3_HEADERS="CF-Access-Client-Id=xxx.access,CF-Access-Client-Secret=yyy"`.
    #[arg(long = "s3-header", env = "HOARD_S3_HEADERS", value_delimiter = ',', hide_env_values = true)]
    pub(crate) s3_headers: Vec<String>,

    /// Where the local model server (the compose files' `llm` service, or `cargo xtask dev --llm`) listens, as
    /// seen from this server. Settings → AI tagging → Local model talks to it.
    #[arg(long, env = "HOARD_LOCAL_LLM_URL", default_value = "http://llm:8080/v1")]
    pub(crate) local_llm_url: String,

    /// OpenAI-compatible base URL for the LLM tagger, e.g. `https://api.openai.com/v1` or
    /// `http://localhost:11434/v1` (Ollama). Unset runs fully offline with the rule tagger only.
    #[arg(skip)]
    pub(crate) llm_url: Option<String>,

    /// Model name for the LLM tagger, as the endpoint knows it (without one the tagger stays off).
    #[arg(skip)]
    pub(crate) llm_model: Option<String>,

    #[arg(skip)]
    pub(crate) llm_api_key: Option<String>,

    /// Send texture thumbnails to the LLM (needs a vision-capable model).
    #[arg(skip)]
    pub(crate) llm_vision: bool,

    /// Assets per LLM request.
    #[arg(skip = 40_usize)]
    pub(crate) llm_batch: usize,

    /// Run as the desktop app's server (see [`Config::desktop`]).
    #[arg(skip)]
    pub(crate) desktop: bool,

    /// The desktop app as sold on Steam: its Steam app id (see [`Config::on_steam`]).
    #[arg(skip)]
    pub(crate) steam_app: Option<u32>,
}

/// Settings that used to be read from the environment. They're changed in the portal's Settings now; a server
/// still started with one says so rather than quietly ignoring it.
const RETIRED_ENV: &[&str] = &[
    "HOARD_UPDATE_CHECK",
    "HOARD_MAX_UPLOAD_MB",
    "HOARD_MAX_EXPAND_MB",
    "HOARD_MAX_FILES",
    "HOARD_RENDER",
    "HOARD_BLENDER",
    "HOARD_UNREAL_CONVERT",
    "HOARD_SOUNDFONT",
    "HOARD_FFMPEG",
    "HOARD_PUBLIC_URL",
    "HOARD_WORKERS",
    "HOARD_LLM_URL",
    "HOARD_LLM_MODEL",
    "HOARD_LLM_API_KEY",
    "HOARD_LLM_VISION",
    "HOARD_LLM_BATCH",
    "HOARD_TLS_CERT",
    "HOARD_TLS_KEY",
    "HOARD_TLS_SELF_SIGNED",
    "HOARD_TLS_NAMES",
    "HOARD_HTTP3",
];

/// Warn about each retired setting variable that's still set.
pub(crate) fn warn_retired_env() {
    for name in RETIRED_ENV.iter().filter(|n| std::env::var_os(n).is_some()) {
        tracing::warn!("{name} is no longer read: change it in the portal's Settings instead");
    }
    if std::env::var_os("HOARD_TOKEN").is_some() {
        tracing::warn!(
            "HOARD_TOKEN is no longer read: sign in to the portal with an account, and give scripts an access token \
             from Settings → Account"
        );
    }
}

impl Config {
    /// The desktop app's server: one person's library in `data_dir`, with thumbnails, tools and models in
    /// `cache_dir`, the portal from `web_dir`, listening on `listen` (a loopback address). Nothing is read from the
    /// command line or the environment.
    #[must_use]
    pub fn desktop(data_dir: PathBuf, cache_dir: PathBuf, web_dir: PathBuf, listen: SocketAddr) -> Self {
        let mut cfg = Self::parse_from(["hoardd"]);
        cfg.listen = listen;
        cfg.data_dir = data_dir;
        cfg.files_dir = None;
        cfg.cache_dir = Some(cache_dir);
        cfg.web_dir = web_dir;
        cfg.setup_code = None;
        cfg.reset_password = None;
        cfg.https_off = false;
        // The app updates itself.
        cfg.update_check = false;
        cfg.storage = StorageKind::Local;
        // `cargo xtask llm`'s address, or a llama-server of your own on its default port.
        "http://127.0.0.1:8080/v1".clone_into(&mut cfg.local_llm_url);
        cfg.desktop = true;
        cfg
    }

    /// The desktop app from Steam, as Steam app `app`: Settings → About links to its store page.
    #[must_use]
    pub fn on_steam(mut self, app: u32) -> Self {
        self.steam_app = Some(app);
        self
    }

    /// Where an install from before library locations kept its files with `--storage local`.
    pub(crate) fn blobs_dir(&self) -> PathBuf {
        self.files_dir.clone().unwrap_or_else(|| self.data_dir.join("blobs"))
    }
    fn cache_root(&self) -> &std::path::Path {
        self.cache_dir.as_deref().unwrap_or(&self.data_dir)
    }
    pub(crate) fn thumbs_dir(&self) -> PathBuf {
        self.cache_root().join("thumbs")
    }
    pub(crate) fn staging_dir(&self) -> PathBuf {
        self.cache_root().join("staging")
    }
    pub(crate) fn tmp_dir(&self) -> PathBuf {
        self.cache_root().join("tmp")
    }
    /// A work folder of its own in [`Self::tmp_dir`], named from `prefix`, that's removed when it's dropped: when the
    /// work fails partway, and when it's stopped (a job's future dropped at its next wait), not only when it's done.
    pub(crate) fn scratch(&self, prefix: &str) -> std::io::Result<tempfile::TempDir> {
        let tmp = self.tmp_dir();
        std::fs::create_dir_all(&tmp)?;
        tempfile::Builder::new().prefix(prefix).tempdir_in(tmp)
    }
    pub(crate) fn models_dir(&self) -> PathBuf {
        self.cache_root().join("models")
    }
    pub(crate) fn tools_dir(&self) -> PathBuf {
        self.cache_root().join("tools")
    }
    /// What's slow to work out from the library, saved as last worked out for the next start (`db::Kept`).
    pub(crate) fn kept_dir(&self) -> PathBuf {
        self.cache_root().join("kept")
    }
    pub(crate) fn backups_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
    /// SoundFonts uploaded in Settings.
    pub(crate) fn soundfonts_dir(&self) -> PathBuf {
        std::path::absolute(self.data_dir.join("soundfonts")).unwrap_or_else(|_| self.data_dir.join("soundfonts"))
    }
    pub(crate) fn db_path(&self) -> PathBuf {
        self.data_dir.join("hoard.db")
    }
}
