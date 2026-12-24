This beta brings back Browse's pictures and adds a sleep timer, a quick way to jump anywhere, and two languages. mcloudfast is still in early development, so expect rough edges. You need Spotify Premium.

## Update

Press **Update** in the app, or run the install command again.

**On macOS**, the first start after an update asks for your Mac's password. Enter it and press **Always Allow**. [Why it asks](https://github.com/mcloudHQ/mcloudfast#update).

## Install

**Windows** (PowerShell):

```powershell
irm https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.ps1 | iex
```

**macOS and Linux** (terminal):

```sh
curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh
```

Then follow [Sign in](https://github.com/mcloudHQ/mcloudfast#sign-in), including its last step, which sets up playback on your computer. If a song does not play, see [this section](https://github.com/mcloudHQ/mcloudfast#if-a-song-does-not-play).

## New

- **Sleep timer.** Stop the music after 5 to 60 minutes, or at the end of the song. It is in the menu of the song that is playing.
- **Go anywhere with Ctrl+K** (Cmd+K on a Mac). Type a page, one of your playlists or a recent search.
- **Drag an album** onto a playlist or Liked Songs to add its songs.
- **Sort by artist.** Click a table's Title heading until it says Artist.
- **Indonesian and Vietnamese.**

## Fixed

- **Browse shows its pictures again.** The wide photos on artist pages, upcoming concerts and the play counts of songs are back too. The first beta could not load them.

## Please test

Windows and Linux have had little testing. If something breaks or looks wrong, [open an issue](https://github.com/mcloudHQ/mcloudfast/issues) and say which system you use.

## Thanks

This beta is built on [Spotifast](https://github.com/crmne/spotifast) 0.18.1-beta.3 by @crmne and its contributors, who made everything under New.
