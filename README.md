<p align="center">
  <img src="docs/assets/images/mcloud-logo.jpg" alt="mcloud logo" width="96" height="96">
</p>

<h1 align="center">mcloudfast</h1>

<p align="center">
  The mcloud Apple Music look as a native Spotify client.<br>
  Written in Rust with egui, for Linux, macOS and Windows.
</p>

---

## What it is

mcloudfast brings the design of the [mcloud](https://github.com/mcloudHQ/mcloud)
theme to a native desktop app. There is no browser or Electron underneath:
it draws on the GPU, so it starts quickly and stays light.

- Apple Music sidebar, floating glass player, album, artist and playlist pages
- Light and dark mode
- Synced lyrics
- 10-band equalizer
- MilkDrop visualizer and Winamp skins
- Built-in playback through librespot, or Spotify's own engine through Soloist

## Install

You need Spotify Premium.

**Windows:** open PowerShell and run:

```powershell
iwr -useb https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex
```

It installs mcloudfast for your user, adds it to the Start menu and opens it.
Run the same command again to update.

If you already use Spotifast, mcloudfast starts with a copy of its settings
and your Client ID, so you only press **Sign in** once. Spotifast stays
installed, signed in and unchanged.

To uninstall:

```powershell
& ([scriptblock]::Create((iwr -useb https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1))) -Uninstall
```

**macOS and Linux:** build it yourself for now.

## Sign in

Spotify asks everyone to register the app once. It takes about two minutes.

1. Create an app in the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Add `http://127.0.0.1:8989/login` as its Redirect URI and tick **Web API**.
3. Open mcloudfast, paste the Client ID and sign in from your browser.

## If a song does not play

Spotify refuses the built-in player on some accounts, and mcloudfast then says
"Spotify won't let this computer play this song right now". Reinstalling does
not help. Open **Settings > Spotify Soloist** and follow the steps: it plays
through Spotify's own player on your computer instead.

## Build

You need [Rust](https://rustup.rs/). The repository pins the toolchain. For
the MilkDrop visualizer you also need CMake, a C++ compiler and libclang.

```sh
git clone https://github.com/mcloudHQ/mcloudfast.git
cd mcloudfast
cargo run --release
```

To build without MilkDrop:

```sh
cargo run --release --no-default-features --features soloist-native-audio
```

To look around without a Spotify account:

```sh
cargo run --features demo -- --demo --demo-show mcloud
```

## Files

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Settings | `%APPDATA%\mcloudHQ\mcloudfast` | `~/.config/mcloudfast` | `~/Library/Application Support/io.github.mcloudHQ.mcloudfast` |
| Session, history and cache | `%LOCALAPPDATA%\mcloudHQ\mcloudfast` | `~/.local/state/mcloudfast`, `~/.cache/mcloudfast` | the same folder, `~/Library/Caches/io.github.mcloudHQ.mcloudfast` |

mcloudfast has no telemetry and does not check for updates by itself.
Upstream's pages under `docs/` describe Spotifast and use its folder names.

## Credits

- Built on [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino.
- Design from [mcloud](https://github.com/mcloudHQ/mcloud).
- Uses [egui](https://github.com/emilk/egui) and [librespot](https://github.com/librespot-org/librespot).

## License

[MIT](LICENSE). Not affiliated with Spotify or Apple.
