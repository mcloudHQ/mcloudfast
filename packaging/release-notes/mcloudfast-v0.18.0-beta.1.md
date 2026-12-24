The first beta of mcloudfast: the look of [mcloud](https://github.com/mcloudHQ/mcloud) in a small native Spotify app. It is still in early development, so expect rough edges. You need Spotify Premium.

## Install

**Windows** (PowerShell):

```powershell
irm https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex
```

**macOS and Linux** (terminal):

```sh
curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh
```

Then follow [Sign in](https://github.com/mcloudHQ/mcloudfast#sign-in). If a song does not play, see [this section](https://github.com/mcloudHQ/mcloudfast#if-a-song-does-not-play).

## New

- **mcloud's design in a native app.** The Apple Music sidebar, the floating glass player, and the album, artist and playlist pages, in light and dark.
- **An app of its own.** It installs beside Spotifast and starts with a copy of its settings. Spotifast stays unchanged.
- **It tells you about new versions.** The button in the notice runs the installer for you.

## Please test

The macOS and Linux versions have been installed on GitHub's test machines, but nobody has used them day to day yet. If something breaks or looks wrong, [open an issue](https://github.com/mcloudHQ/mcloudfast/issues) and say which system you use.

## Thanks

mcloudfast is built on [Spotifast](https://github.com/crmne/spotifast) 0.18.0 by @crmne and its contributors.
