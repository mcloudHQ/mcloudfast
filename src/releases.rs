//! mcloudfast's own releases: whether there is a newer one, and the installer
//! that puts it in place.
//!
//! [`crate::updates`] knows Spotifast's releases, and is off. This only asks
//! GitHub which releases there are; the installer the app was installed with
//! does the rest, when the person asks for it.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The release this build is. The release workflow names it; a build from
/// source is newer than every beta of its version.
pub const RUNNING: &str = match option_env!("MCLOUDFAST_RELEASE") {
    Some(release) => release,
    None => env!("CARGO_PKG_VERSION"),
};

/// What the release workflow's tags start with, before the version.
const TAG: &str = "mcloudfast-v";

const LATEST: &str = "https://api.github.com/repos/mcloudHQ/mcloudfast/releases?per_page=20";

/// What the names of the downloads for this system start with.
const DOWNLOAD: &str = if cfg!(windows) {
    "mcloudfast-windows-"
} else if cfg!(target_os = "macos") {
    "mcloudfast-macos-"
} else {
    "mcloudfast-linux-"
};

/// A release newer than this build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

/// The newest release there is, if it is newer than this build. Blocks.
pub fn check(proxy: &crate::settings::ProxyConfig) -> Result<Option<Release>, String> {
    let error = |error: reqwest::Error| error.without_url().to_string();
    let releases = crate::http::blocking_builder(proxy)?
        .build()
        .and_then(|client| client.get(LATEST).send())
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::json)
        .map_err(error)?;
    Ok(newest(&releases, RUNNING))
}

/// The newest of GitHub's `releases` with a download for this system, if it
/// is newer than `running`.
fn newest(releases: &serde_json::Value, running: &str) -> Option<Release> {
    let running = order(running)?;
    releases
        .as_array()?
        .iter()
        .filter(|release| release["draft"] != true)
        .filter(|release| {
            release["assets"].as_array().is_some_and(|assets| {
                assets
                    .iter()
                    .filter_map(|asset| asset["name"].as_str())
                    .any(|name| name.starts_with(DOWNLOAD))
            })
        })
        .filter_map(|release| {
            let version = release["tag_name"].as_str()?.strip_prefix(TAG)?;
            let found = Release {
                version: version.to_owned(),
                url: release["html_url"].as_str()?.to_owned(),
            };
            Some((order(version)?, found))
        })
        .filter(|(version, _)| *version > running)
        .max_by_key(|(version, _)| *version)
        .map(|(_, release)| release)
}

/// `1.2.3` or `1.2.3-beta.4` as numbers that compare: a version comes after
/// all of its betas.
fn order(version: &str) -> Option<[u64; 4]> {
    let (numbers, beta) = match version.split_once("-beta.") {
        Some((numbers, beta)) => (numbers, beta.parse().ok()?),
        None => (version, u64::MAX),
    };
    let mut numbers = numbers.split('.').map(|number| number.parse().ok());
    let order = [numbers.next()??, numbers.next()??, numbers.next()??, beta];
    numbers.next().is_none().then_some(order)
}

/// Whether the installer put this copy where it is, so that running it again
/// replaces this copy rather than adding another.
pub fn installed() -> bool {
    std::env::current_exe().is_ok_and(|exe| {
        places()
            .iter()
            .any(|place| exe.starts_with(place) || same(&exe, place))
    })
}

fn same(exe: &Path, place: &Path) -> bool {
    place
        .canonicalize()
        .is_ok_and(|place| exe.canonicalize().is_ok_and(|exe| exe.starts_with(place)))
}

/// Where the installer puts the app.
fn places() -> Vec<PathBuf> {
    let Some(user) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    if cfg!(windows) {
        vec![user.data_local_dir().join("Programs").join("mcloudfast")]
    } else if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/Applications/mcloudfast.app"),
            user.home_dir().join("Applications/mcloudfast.app"),
        ]
    } else {
        vec![user.home_dir().join(".local/bin/mcloudfast")]
    }
}

/// Starts the installer, which closes this app, replaces it and opens it
/// again. What it says goes to its own window on Windows and to `log`
/// elsewhere.
pub fn install(log: &Path) -> std::io::Result<()> {
    let mut command = installer(log)?;
    command.stdin(Stdio::null()).spawn().map(|_| ())
}

#[cfg(windows)]
fn installer(_log: &Path) -> std::io::Result<Command> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
        // The window stays open only when there is something to read in it.
        .arg(
            "try { irm https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex } \
             catch { Write-Host $_ -ForegroundColor Red; Start-Sleep -Seconds 60 }",
        )
        .creation_flags(CREATE_NEW_CONSOLE);
    Ok(command)
}

#[cfg(unix)]
fn installer(log: &Path) -> std::io::Result<Command> {
    use std::os::unix::process::CommandExt;
    let log = std::fs::File::create(log)?;
    let mut command = Command::new("/bin/sh");
    command
        .args([
            "-c",
            "curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh",
        ])
        // Its own group, so closing the app does not end it.
        .process_group(0)
        .stdout(log.try_clone()?)
        .stderr(log);
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, asset: &str) -> serde_json::Value {
        serde_json::json!({
            "tag_name": tag,
            "html_url": format!("https://github.com/mcloudHQ/mcloudfast/releases/tag/{tag}"),
            "draft": false,
            "assets": [{ "name": asset }],
        })
    }

    #[test]
    fn the_newest_release_for_this_system_is_offered() {
        let ours = format!("{DOWNLOAD}x64.zip");
        let releases = serde_json::json!([
            release("v9.0.0", &ours),
            release("mcloudfast-v0.19.0", "mcloudfast-other-x64.zip"),
            release("mcloudfast-v0.18.0-beta.2", &ours),
            release("mcloudfast-v0.18.0-beta.10", &ours),
            release("mcloudfast-v0.18.0-beta.9", &ours),
        ]);
        let found = newest(&releases, "0.18.0-beta.1").unwrap();
        assert_eq!(found.version, "0.18.0-beta.10");
        assert!(found.url.ends_with("/mcloudfast-v0.18.0-beta.10"));
        assert_eq!(newest(&releases, "0.18.0-beta.10"), None);
        // The version itself, and a build from source, are past its betas.
        assert_eq!(newest(&releases, "0.18.0"), None);
        assert_eq!(newest(&serde_json::json!([]), "0.18.0"), None);
        assert_eq!(newest(&serde_json::json!({}), "0.18.0"), None);
    }

    #[test]
    fn versions_compare_by_number() {
        assert!(order("0.18.10") > order("0.18.9"));
        assert!(order("0.18.0") > order("0.18.0-beta.3"));
        assert!(order("0.18.1-beta.1") > order("0.18.0"));
        for odd in ["", "1.2", "1.2.3.4", "1.2.x", "1.2.3-rc.1"] {
            assert_eq!(order(odd), None, "{odd}");
        }
        assert!(order(RUNNING).is_some(), "{RUNNING} is a release's name");
    }

    #[test]
    fn a_copy_from_elsewhere_is_not_the_installers() {
        assert!(!installed());
        assert!(!places().is_empty());
    }
}
