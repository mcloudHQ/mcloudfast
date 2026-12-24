<p align="center">
  <img src="docs/assets/images/mcloud-logo.jpg" alt="mcloud logo" width="96" height="96">
</p>

<h1 align="center">mcloudfast</h1>

<p align="center">
  The mcloud Apple Music look as a native Spotify client.<br>
  Written in Rust with egui, for Linux, macOS and Windows.
</p>

---

> [!NOTE]
> **mcloudfast is in early development.** It is good enough to use every day,
> but expect rough edges, and parts of mcloud's design that are not here yet.
> If something breaks or looks wrong,
> [open an issue](https://github.com/mcloudHQ/mcloudfast/issues) and say which
> system you use. A screenshot helps.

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
irm https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex
```

**macOS and Linux:** open a terminal and run:

```sh
curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh
```

The command installs mcloudfast for your user, adds it to your apps and opens
it. Your system needs to be Windows 10 or 11, macOS 11 or newer, or a Linux
with glibc 2.39 or newer, such as Ubuntu 24.04. The macOS and Linux versions
have had little testing so far, so reports from there are especially welcome.

If you already use Spotifast, mcloudfast starts with a copy of its settings
and your Client ID, so you only press **Sign in**. On macOS you also
[set up playback](#sign-in) again. Spotifast stays installed, signed in and
unchanged.

### Update

mcloudfast tells you when there is a new version. Press **Update**, or run the
same command again. Your settings and sign-in stay.

**On macOS**, the first start after an update asks for your Mac's password,
to let mcloudfast use its sign-in in your Keychain. Enter it and press
**Always Allow**. macOS asks because the app is not signed with an Apple
certificate, so every new version looks like a different app to it. If you
press **Deny**, you may have to sign in again.

### Uninstall

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1))) -Uninstall
```

```sh
curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh -s -- --uninstall
```

The downloads are not signed with a paid Windows or Apple certificate. If you
would rather not run them, you can read the scripts first or
[build it yourself](#build).

## Sign in

Spotify asks everyone to register the app once. It takes about two minutes.

1. Create an app in the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Add `http://127.0.0.1:8989/login` as its Redirect URI and tick **Web API**.
3. Open mcloudfast, paste the Client ID and sign in from your browser.
4. To play on this computer, press the devices button in the player, choose
   **Set up playback here** and approve it in your browser. Without this step
   mcloudfast only controls your other devices, and parts of the artist pages
   stay empty.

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

### Try it on a Mac

This builds `mcloudfast.app` for your Mac and installs it the way the install
command does. You need the Xcode command line tools and, for MilkDrop, CMake:

```sh
xcode-select --install
brew install cmake
```

Then, in the repository:

```sh
cargo build --release --locked
bash packaging/macos/bundle.sh target/release/spotifast target/dist/mcloudfast.app 0.18.0
tar -czf target/mcloudfast-macos.tar.gz -C target/dist mcloudfast.app
MCLOUDFAST_ARCHIVE=target/mcloudfast-macos.tar.gz sh install.sh
```

Check that it opens, signs in, plays a song and answers the media keys, and
that Spotifast, if you have it, still works as before. `sh install.sh
--uninstall` removes it again.

## Files

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Settings | `%APPDATA%\mcloudHQ\mcloudfast` | `~/.config/mcloudfast` | `~/Library/Application Support/io.github.mcloudHQ.mcloudfast` |
| Session, history and cache | `%LOCALAPPDATA%\mcloudHQ\mcloudfast` | `~/.local/state/mcloudfast`, `~/.cache/mcloudfast` | the same folder, `~/Library/Caches/io.github.mcloudHQ.mcloudfast` |

mcloudfast has no telemetry. Once a day it asks GitHub whether there is a new
version, which you can turn off in **Settings > Updates**.
Upstream's pages under `docs/` describe Spotifast and use its folder names.

## Credits

- Built on [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino.
- Design from [mcloud](https://github.com/mcloudHQ/mcloud).
- Uses [egui](https://github.com/emilk/egui) and [librespot](https://github.com/librespot-org/librespot).

## License

[MIT](LICENSE). Not affiliated with Spotify or Apple.
