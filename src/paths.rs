//! Where Spotifast keeps its files.
//!
//! Configuration, durable non-secret state, and disposable caches live in the
//! platform's conventional directories, or, for a copy started from the
//! portable Windows zip, in `mcloudfast-data` next to the executable (#703).
//! The first start takes over a copy of Spotifast's settings.
//! Spotify grants use the platform store; the token paths below are retained
//! only for migration and sign-out cleanup.

use std::path::{Path, PathBuf};

/// Where Spotifast's folders are: the per-user folders, or a portable copy's
/// own. A new portable folder copies the per-user settings and state, except
/// the single-instance files a running installed copy holds locked and the
/// logs of its runs.
const FOLDERS: fastframe_dirs::App = fastframe_dirs::App {
    not_copied: NOT_COPIED,
    ..fastframe_dirs::App::new(crate::brand::SLUG, "io.github", "mcloudHQ", "mcloudfast")
};

/// Spotifast's per-user folders, which a first start copies from.
const SPOTIFAST: fastframe_dirs::App =
    fastframe_dirs::App::new("spotifast", "me", "paolino", "spotifast");

/// The data folder of a portable Spotifast to copy from instead of
/// [`SPOTIFAST`], which only the installer knows how to find.
const IMPORT_FROM: &str = "MCLOUDFAST_IMPORT_FROM";

const NOT_COPIED: &[&str] = &[
    "instance",
    "spotifast.log",
    "spotifast.1.log",
    "spotifast.previous.log",
    "panic.log",
];

/// What a first start leaves with Spotifast besides [`NOT_COPIED`]: Soloist,
/// whose files a running player holds and which is fetched again, and the Web
/// API grants an old version kept in files (see
/// [`crate::credentials::leave_web_grants`]).
const NOT_IMPORTED: &[&str] = &[
    "soloist",
    "web_api_token.json",
    "shared_web_api_token.json",
    "personal_web_api_token.json",
];

/// Starts `own`, folders no copy of mcloudfast has used yet, with a copy of
/// the settings in `from`, Spotifast's, and of what it saved for playback.
/// Never a move: Spotifast keeps its own and stays signed in. `true` when
/// something was copied.
///
/// Each folder is filled beside its place and then moved into it, the settings
/// last, so a copy that was interrupted is finished at the next start.
fn import(own: &AppDirs, from: &AppDirs) -> std::io::Result<bool> {
    if own.settings_file().exists() || !from.settings_file().exists() {
        return Ok(false);
    }
    // macOS keeps both in one folder.
    let one_folder = own.config == own.state;
    if !one_folder && from.state.exists() {
        place(&from.state, &own.state, Some(&from.state))?;
    }
    place(
        &from.config,
        &own.config,
        one_folder.then_some(from.state.as_path()),
    )?;
    Ok(true)
}

/// Copies `from` to `to`. With `signed_in`, the state folder the grants of
/// `from` belong to, the copy gets a profile of its own for them.
fn place(from: &Path, to: &Path, signed_in: Option<&Path>) -> std::io::Result<()> {
    let mut partial = to.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    if partial.exists() {
        std::fs::remove_dir_all(&partial)?;
    }
    copy_folder(from, &partial, &[NOT_COPIED, NOT_IMPORTED].concat())?;
    if let Some(source) = signed_in {
        crate::credentials::adopt_profile(&partial, source)?;
        crate::credentials::leave_web_grants(&partial)?;
        if cfg!(target_os = "macos") {
            crate::credentials::adopt_nothing(&partial)?;
        }
    }
    // The folder may be there already: the single-instance lock is taken
    // before the folders are looked up. What it holds stays.
    std::fs::create_dir_all(to)?;
    let mut names = std::fs::read_dir(&partial)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort_by_key(|name| name == "settings.json");
    for name in names {
        let own = to.join(&name);
        if !own.exists() {
            std::fs::rename(partial.join(&name), own)?;
        }
    }
    std::fs::remove_dir_all(&partial)
}

/// Copies `from` to `to`, except the entries directly in it that `skipped`
/// names.
fn copy_folder(from: &Path, to: &Path, skipped: &[&str]) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skipped.iter().any(|skipped| name == *skipped) {
            continue;
        }
        // Links are left behind: what they name stays Spotifast's.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_folder(&entry.path(), &to.join(name), &[])?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), to.join(name))?;
        }
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct AppDirs {
    pub config: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}

impl From<fastframe_dirs::Dirs> for AppDirs {
    fn from(dirs: fastframe_dirs::Dirs) -> Self {
        Self {
            config: dirs.config,
            state: dirs.state,
            cache: dirs.cache,
        }
    }
}

/// The folders [`AppDirs::discover`] chose, and what to log about them once
/// logging has started.
pub struct Found {
    pub dirs: AppDirs,
    /// Whether `dirs` is a portable copy's own folder.
    portable: bool,
    lines: Vec<(log::Level, String)>,
}

impl Found {
    /// Folders chosen elsewhere, such as a demo's, with nothing to log.
    pub fn given(dirs: AppDirs) -> Self {
        Self {
            dirs,
            portable: false,
            lines: Vec::new(),
        }
    }

    /// Where eframe remembers the main window: in a portable copy's own
    /// folder, or in eframe's per-user one (#1144).
    pub fn window_file(&self) -> Option<PathBuf> {
        if self.portable {
            Some(self.dirs.portable_window_file())
        } else {
            installed_window_file()
        }
    }

    pub fn log(&self) {
        for (level, line) in &self.lines {
            log::log!(*level, "{line}");
        }
    }
}

impl AppDirs {
    /// The folders this copy uses: a portable copy's own, made the first
    /// time from the per-user ones, or the per-user ones. Call it once this
    /// process is the running copy, before the window opens.
    pub fn discover() -> Found {
        let imported = Self::import_spotifast();
        let found = FOLDERS.discover(|copy, from| {
            // The copy starts with the sign-in it was made from, under
            // credential entries of its own.
            crate::credentials::adopt_profile(&copy.state, &from.state)
        });
        let dirs = found.dirs.map_or_else(Self::fallback, Self::from);
        let mut lines: Vec<_> = describe(&dirs, &found.mode).into_iter().collect();
        lines.extend(imported);
        let portable = matches!(found.mode, fastframe_dirs::Mode::Portable { .. });
        if portable {
            // The per-user file may be an installed copy's, so it stays.
            if let Some(from) = installed_window_file()
                && let Err(error) = adopt_window_file(&from, &dirs.portable_window_file())
            {
                lines.push((
                    log::Level::Warn,
                    format!("unable to copy {}: {error}", from.display()),
                ));
            }
            // Its sign-in follows the folder when it moves to another drive.
            if let Err(error) = crate::credentials::keep_profile(&dirs.state) {
                lines.push((
                    log::Level::Warn,
                    format!("unable to record the portable credential profile: {error}"),
                ));
            }
        }
        Found {
            dirs,
            portable,
            lines,
        }
    }

    /// The first start's copy of what Spotifast keeps, and what to log about
    /// it. A copy that fails only means starting with nothing.
    fn import_spotifast() -> Option<(log::Level, String)> {
        let own = Self::from(FOLDERS.installed()?);
        let from = match std::env::var_os(IMPORT_FROM) {
            Some(folder) => fastframe_dirs::Dirs::inside(Path::new(&folder)),
            None => SPOTIFAST.installed()?,
        };
        let from = Self::from(from);
        match import(&own, &from) {
            Ok(false) => None,
            Ok(true) => Some((
                log::Level::Info,
                format!(
                    "started from Spotifast's settings in {}",
                    from.config.display()
                ),
            )),
            Err(error) => Some((
                log::Level::Warn,
                format!(
                    "unable to copy Spotifast's settings from {}: {error}",
                    from.config.display()
                ),
            )),
        }
    }

    /// The per-user folders, which an installed copy uses whether or not
    /// this copy is portable.
    pub fn installed() -> Self {
        FOLDERS.installed().map_or_else(Self::fallback, Self::from)
    }

    /// The single-instance slot's scope for a portable copy, so it never
    /// hands its launches to an installed copy, or to a portable copy in
    /// another folder, which keep other settings.
    pub fn instance_scope() -> Option<String> {
        FOLDERS.portable().instance_scope()
    }

    /// No home folder at all: the current directory.
    fn fallback() -> Self {
        let fallback = std::env::current_dir().unwrap_or_default();
        Self {
            config: fallback.join("mcloudfast-config"),
            state: fallback.join("mcloudfast-state"),
            cache: fallback.join("mcloudfast-cache"),
        }
    }

    /// What eframe remembers about a portable copy's main window.
    fn portable_window_file(&self) -> PathBuf {
        self.state.join("app.ron")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    /// Winamp skins the listener has added, as `.wsz` files or folders.
    pub fn skins_dir(&self) -> PathBuf {
        self.config.join("skins")
    }

    /// MilkDrop presets, as `.milk` files, in folders or not, with any
    /// textures they use in a `textures` folder inside.
    pub fn milkdrop_dir(&self) -> PathBuf {
        self.config.join("milkdrop")
    }

    pub fn session_file(&self) -> PathBuf {
        self.state.join("session.json")
    }

    /// What was played here, which Spotify never hears about and so
    /// cannot tell us later. See [`crate::history`].
    pub fn history_file(&self) -> PathBuf {
        self.state.join("history.json")
    }

    pub fn shared_web_token_file(&self) -> PathBuf {
        self.state.join("shared_web_api_token.json")
    }

    pub fn personal_web_token_file(&self) -> PathBuf {
        self.state.join("personal_web_api_token.json")
    }

    pub fn legacy_web_token_file(&self) -> PathBuf {
        self.state.join("web_api_token.json")
    }

    /// The log of the current run, replaced at every start.
    pub fn log_file(&self) -> PathBuf {
        self.state.join("spotifast.log")
    }

    /// Where a panic is recorded before the process dies of it.
    pub fn panic_log(&self) -> PathBuf {
        self.state.join("panic.log")
    }

    pub fn credentials_dir(&self) -> PathBuf {
        self.state.join("credentials")
    }

    /// Optional proxy password, owner-only, never written to settings.json.
    pub fn proxy_secret_file(&self) -> PathBuf {
        self.state.join("proxy_password")
    }

    pub fn volume_dir(&self) -> PathBuf {
        self.state.join("volume")
    }

    pub fn audio_cache_dir(&self) -> PathBuf {
        self.cache.join("audio")
    }

    pub fn art_cache_dir(&self) -> PathBuf {
        self.cache.join("art")
    }

    /// Pictures of the installed skins, for their cards in Settings.
    pub fn skin_preview_dir(&self) -> PathBuf {
        self.cache.join("skin-previews")
    }

    pub fn lyrics_cache_dir(&self) -> PathBuf {
        self.cache.join("lyrics")
    }

    pub fn playlist_cache_dir(&self) -> PathBuf {
        self.cache.join("playlists")
    }

    pub fn account_playlist_cache_dir(&self, account_id: &str) -> PathBuf {
        self.playlist_cache_dir().join(path_component(account_id))
    }

    /// Where one playlist's pages are kept for an account.
    pub fn playlist_cache_file(&self, account_id: &str, playlist_id: &str) -> PathBuf {
        self.account_playlist_cache_dir(account_id)
            .join(format!("{}.json", path_component(playlist_id)))
    }

    pub fn liked_songs_cache_file(&self, account_id: &str) -> PathBuf {
        self.cache
            .join("liked-songs")
            .join(account_file_name(account_id))
    }

    /// The account's last playlist list, shown while it is read again.
    pub fn library_cache_file(&self, account_id: &str) -> PathBuf {
        self.cache
            .join("library")
            .join(account_file_name(account_id))
    }

    /// The account's last Home shelves, shown while Home is read again.
    pub fn home_cache_file(&self, account_id: &str) -> PathBuf {
        self.cache.join("home").join(account_file_name(account_id))
    }

    /// The account snapshots the backend writes as it goes: the playlist
    /// list, Home and Liked Songs.
    pub fn account_snapshot_dirs(&self) -> [PathBuf; 3] {
        [
            self.cache.join("library"),
            self.cache.join("home"),
            self.cache.join("liked-songs"),
        ]
    }

    /// Every cache that holds an account's library: the playlist pages and
    /// the snapshots. Signing out removes them all.
    pub fn account_cache_dirs(&self) -> [PathBuf; 4] {
        let [library, home, liked] = self.account_snapshot_dirs();
        [self.playlist_cache_dir(), library, home, liked]
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in [&self.config, &self.state, &self.cache] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

/// A Spotify id as one file or folder name. Playlist ids and most account
/// ids are plain letters and digits and keep their name, so caches written
/// before stay found; anything else, such as the `|-|shadow|-|` username
/// Windows refuses as a folder (#1233), is hex encoded behind a `~`, which
/// no plain id contains.
fn path_component(id: &str) -> String {
    let plain = !id.is_empty()
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    if plain {
        return id.to_string();
    }
    let hex: String = id.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("~{hex}")
}

/// One account's JSON file name. Hex encoding also keeps unusual account
/// IDs within the cache root.
fn account_file_name(account_id: &str) -> String {
    let account: String = account_id
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{account}.json")
}

/// What eframe remembers about the main window, in the folder it picks
/// itself, which on Windows is `%APPDATA%\mcloudfast\data`.
pub fn installed_window_file() -> Option<PathBuf> {
    eframe::storage_dir(crate::brand::SLUG).map(|dir| dir.join("app.ron"))
}

/// Gives a portable copy that has no window file yet a copy of `from`, so
/// the window opens as it was left. Later runs keep their own.
fn adopt_window_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        return Ok(());
    }
    match std::fs::read(from) {
        Ok(contents) => fastframe_file::write(to, contents),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// The log line for the folders a copy uses, `dirs`, chosen for `mode`. An
/// installed copy says nothing.
fn describe(dirs: &AppDirs, mode: &fastframe_dirs::Mode) -> Option<(log::Level, String)> {
    Some(match mode {
        fastframe_dirs::Mode::Installed => return None,
        fastframe_dirs::Mode::Portable {
            folder,
            copied_from: None,
        } => (
            log::Level::Info,
            format!("portable copy: keeping files in {}", folder.display()),
        ),
        fastframe_dirs::Mode::Portable {
            folder,
            copied_from: Some(from),
        } => (
            log::Level::Info,
            format!(
                "portable copy: keeping files in {}, starting from a copy of the settings in {} and the state in {}",
                folder.display(),
                from.config.display(),
                from.state.display()
            ),
        ),
        fastframe_dirs::Mode::Fallback { folder, error } => (
            log::Level::Warn,
            format!(
                "portable copy, but {} is not usable ({error}); keeping files in {} and {}",
                folder.display(),
                dirs.config.display(),
                dirs.state.display()
            ),
        ),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("spotifast-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// #1233: a username Windows refuses as a folder name gets a name it
    /// accepts, and ordinary ids keep the names their caches already have.
    #[test]
    fn playlist_cache_files_have_names_every_system_accepts() {
        let dirs = AppDirs::from(fastframe_dirs::Dirs::inside(Path::new("/data")));
        let playlists = dirs.playlist_cache_dir();
        assert_eq!(
            dirs.playlist_cache_file("alice", "37i9dQZF1E8LT4nAANitx8"),
            playlists.join("alice").join("37i9dQZF1E8LT4nAANitx8.json")
        );
        assert_eq!(
            dirs.playlist_cache_file("|-|shadow|-|", "37i9dQZF1E8LT4nAANitx8"),
            playlists
                .join("~7c2d7c736861646f777c2d7c")
                .join("37i9dQZF1E8LT4nAANitx8.json")
        );
        for id in ["..", ".", "", "a/b", "a\\b", "con:"] {
            let name = path_component(id);
            assert!(name.starts_with('~'), "{id:?} kept as {name:?}");
        }
    }

    /// #1144: a portable copy remembers its window in its own folder.
    #[test]
    fn a_portable_copy_keeps_its_window_file_in_its_folder() {
        let dirs = AppDirs::from(fastframe_dirs::Dirs::inside(Path::new(
            "/usb/spotifast-data",
        )));
        let portable = Found {
            dirs: dirs.clone(),
            portable: true,
            lines: Vec::new(),
        };
        assert_eq!(
            portable.window_file(),
            Some(PathBuf::from("/usb/spotifast-data/state/app.ron"))
        );
        assert_eq!(Found::given(dirs).window_file(), installed_window_file());
    }

    /// #1144: the first run after the file moved opens the window as it was
    /// left, the per-user file stays for an installed copy, and later runs
    /// keep what the portable copy saved.
    #[test]
    fn a_portable_copy_starts_from_a_copy_of_the_window_file() {
        let dir = folder("window-file");
        let from = dir.join("roaming").join("app.ron");
        let to = dir.join("spotifast-data").join("state").join("app.ron");

        adopt_window_file(&from, &to).unwrap();
        assert!(!to.exists(), "nothing to copy");

        std::fs::create_dir_all(from.parent().unwrap()).unwrap();
        std::fs::write(&from, "installed").unwrap();
        adopt_window_file(&from, &to).unwrap();
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "installed");
        assert!(from.exists(), "copied, never moved");

        std::fs::write(&to, "portable").unwrap();
        adopt_window_file(&from, &to).unwrap();
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "portable");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_log_says_which_folders_a_portable_copy_uses_and_why() {
        let installed = AppDirs::from(fastframe_dirs::Dirs::inside(Path::new("/user")));
        assert!(describe(&installed, &fastframe_dirs::Mode::Installed).is_none());
        let folder = PathBuf::from("/usb/mcloudfast/mcloudfast-data");
        let portable = AppDirs::from(fastframe_dirs::Dirs::inside(&folder));
        let (level, line) = describe(
            &portable,
            &fastframe_dirs::Mode::Portable {
                folder: folder.clone(),
                copied_from: Some(fastframe_dirs::Dirs::inside(Path::new("/user"))),
            },
        )
        .unwrap();
        assert_eq!(level, log::Level::Info);
        assert!(
            line.contains("mcloudfast-data") && line.contains("/user"),
            "{line}"
        );
        let (level, line) = describe(
            &installed,
            &fastframe_dirs::Mode::Fallback {
                folder,
                error: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            },
        )
        .unwrap();
        assert_eq!(level, log::Level::Warn);
        assert!(
            line.contains("not usable") && line.contains("/user"),
            "{line}"
        );
    }

    /// The folders are this app's own, so Spotifast can be installed beside
    /// it, and they never move: the settings and sign-in are in them.
    #[test]
    fn the_per_user_folders_are_this_apps_own() {
        let Some(project) = directories::ProjectDirs::from("io.github", "mcloudHQ", "mcloudfast")
        else {
            return;
        };
        let dirs = AppDirs::installed();
        assert_eq!(dirs.config, project.config_dir());
        assert_eq!(
            dirs.state,
            project.state_dir().unwrap_or(project.data_local_dir())
        );
        assert_eq!(dirs.cache, project.cache_dir());
        let spotifast = AppDirs::from(SPOTIFAST.installed().unwrap());
        assert_ne!(dirs.config, spotifast.config);
        assert_ne!(dirs.state, spotifast.state);
    }

    fn app_dirs(root: &Path) -> AppDirs {
        AppDirs::from(fastframe_dirs::Dirs::inside(root))
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn a_first_start_copies_spotifasts_settings() {
        let root = folder("import");
        let (spotifast, own) = (
            app_dirs(&root.join("spotifast")),
            app_dirs(&root.join("own")),
        );
        write(&spotifast.settings_file(), "theirs");
        write(&spotifast.skins_dir().join("a").join("main.bmp"), "skin");
        write(&spotifast.history_file(), "history");
        write(&spotifast.state.join("instance"), "locked");
        write(&spotifast.log_file(), "log");
        write(&spotifast.state.join("soloist").join("soloist.pid"), "1");
        write(&spotifast.personal_web_token_file(), "token");
        // The app takes its single-instance lock before it looks for them.
        write(&own.state.join("instance").join("instance.lock"), "ours");

        assert!(import(&own, &spotifast).unwrap());

        let read = |path: PathBuf| std::fs::read_to_string(path).unwrap();
        assert_eq!(read(own.settings_file()), "theirs");
        assert_eq!(read(own.skins_dir().join("a").join("main.bmp")), "skin");
        assert_eq!(read(own.history_file()), "history");
        assert_eq!(
            read(own.state.join("instance").join("instance.lock")),
            "ours"
        );
        assert!(!own.state.with_file_name("state.partial").exists());
        assert!(!own.log_file().exists());
        assert!(!own.state.join("soloist").exists());
        assert!(!own.personal_web_token_file().exists());
        // What it saved is found under Spotifast's profile, and kept under one
        // of this app's own.
        assert!(own.state.join("credential-profile").exists());
        assert_eq!(
            own.state.join("credential-profile-source").exists(),
            !cfg!(target_os = "macos")
        );
        assert!(!spotifast.state.join("credential-profile").exists());
        assert!(spotifast.history_file().exists());

        // Later starts leave what was chosen since alone.
        write(&own.settings_file(), "ours");
        assert!(!import(&own, &spotifast).unwrap());
        assert_eq!(read(own.settings_file()), "ours");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_interrupted_copy_is_made_again() {
        let root = folder("import-again");
        let (spotifast, own) = (
            app_dirs(&root.join("spotifast")),
            app_dirs(&root.join("own")),
        );
        write(&spotifast.settings_file(), "theirs");
        write(&spotifast.history_file(), "history");
        write(
            &own.config.with_file_name("config.partial").join("half"),
            "",
        );
        write(&own.state.join("credential-profile"), "own");

        assert!(import(&own, &spotifast).unwrap());

        assert!(own.settings_file().exists());
        assert!(!own.config.join("half").exists());
        assert!(own.history_file().exists());
        let profile = std::fs::read_to_string(own.state.join("credential-profile"));
        assert_eq!(profile.unwrap(), "own", "what is there already stays");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// macOS keeps the settings and the state in one folder.
    #[test]
    fn settings_and_state_in_one_folder_are_copied_once() {
        let root = folder("import-one");
        let one = |name: &str| AppDirs {
            config: root.join(name),
            state: root.join(name),
            cache: root.join(name).join("cache"),
        };
        let (spotifast, own) = (one("spotifast"), one("own"));
        write(&spotifast.settings_file(), "theirs");
        write(&spotifast.history_file(), "history");

        assert!(import(&own, &spotifast).unwrap());

        assert!(own.settings_file().exists() && own.history_file().exists());
        assert_eq!(
            own.state.join("credential-profile-source").exists(),
            !cfg!(target_os = "macos")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn without_spotifast_a_first_start_copies_nothing() {
        let root = folder("import-none");
        let own = app_dirs(&root.join("own"));
        assert!(!import(&own, &app_dirs(&root.join("spotifast"))).unwrap());
        assert!(!own.config.exists());
    }
}
