#!/bin/sh
# mcloudfast - one-line installer for macOS and Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/mcloudHQ/mcloudfast/main/install.sh | sh -s -- --uninstall
#
# Installs the newest release for this user, without sudo, and opens it.
# Running it again updates it. Spotifast is not needed; when it is installed,
# mcloudfast starts with a copy of its settings, and Spotifast itself is left
# as it was, signed in.
set -eu

REPO="${MCLOUDFAST_REPO:-mcloudHQ/mcloudfast}"
# A release's archive already on this computer, to install without downloading.
ARCHIVE="${MCLOUDFAST_ARCHIVE:-}"

if [ -t 1 ]; then
  bold=$(printf '\033[1m'); red=$(printf '\033[31m'); green=$(printf '\033[32m'); reset=$(printf '\033[0m')
else
  bold=''; red=''; green=''; reset=''
fi
case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in tr*) turkish=1 ;; *) turkish='' ;; esac
t() { if [ -n "$turkish" ]; then printf '%s' "$2"; else printf '%s' "$1"; fi; }
step() { printf '%s==>%s %s\n' "$bold" "$reset" "$*"; }
ok() { printf '%sOK%s  %s\n' "$green" "$reset" "$*"; }
die() { printf '%s%s%s\n' "$red" "$*" "$reset" >&2; exit 1; }

action=install
launch=1
while [ $# -gt 0 ]; do
  case "$1" in
    --uninstall) action=uninstall ;;
    --no-launch) launch='' ;;
    *) die "$(t 'Unknown option' 'Bilinmeyen seçenek'): $1" ;;
  esac
  shift
done

[ "$(id -u)" -ne 0 ] || die "$(t 'Run this without sudo.' 'Bu komutu sudo olmadan çalıştırın.')"

data="${XDG_DATA_HOME:-$HOME/.local/share}"
config="${XDG_CONFIG_HOME:-$HOME/.config}"
case "$(uname -s)" in
  Darwin)
    system=macos
    asset=mcloudfast-macos-universal.tar.gz
    # Where it is already, else the usual folder when this user may write to it.
    if [ -d "$HOME/Applications/mcloudfast.app" ] || [ ! -w /Applications ]; then
      app="$HOME/Applications/mcloudfast.app"
    else
      app=/Applications/mcloudfast.app
    fi
    kept="$HOME/Library/Application Support/io.github.mcloudHQ.mcloudfast"
    settings="$kept/settings.json"
    spotifast="$HOME/Library/Application Support/me.paolino.spotifast/settings.json"
    ;;
  Linux)
    system=linux
    case "$(uname -m)" in
      x86_64|amd64) asset=mcloudfast-linux-x64.tar.gz ;;
      aarch64|arm64) asset=mcloudfast-linux-arm64.tar.gz ;;
      *) die "$(t 'mcloudfast has no build for this processor' 'mcloudfast bu işlemci için derlenmedi'): $(uname -m)" ;;
    esac
    app="$HOME/.local/bin/mcloudfast"
    entry="$data/applications/mcloudfast.desktop"
    icon="$data/icons/hicolor/scalable/apps/mcloudfast.svg"
    kept="$config/mcloudfast"
    settings="$kept/settings.json"
    spotifast="$config/spotifast/settings.json"
    ;;
  *) die "$(t 'This script is for macOS and Linux.' 'Bu betik macOS ve Linux içindir.')" ;;
esac

running() { pgrep -u "$(id -u)" -x mcloudfast >/dev/null 2>&1; }

# The app quits by itself when it is asked to end, and saves as it does.
stop_running() {
  running || return 0
  step "$(t 'Closing mcloudfast...' 'mcloudfast kapatılıyor...')"
  pkill -u "$(id -u)" -x mcloudfast || true
  waited=0
  while running; do
    [ "$waited" -lt 15 ] || die "$(t 'mcloudfast is still open. Quit it and run the command again.' 'mcloudfast hâlâ açık. Kapatıp komutu tekrar çalıştırın.')"
    sleep 1
    waited=$((waited + 1))
  done
}

refresh_menu() {
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$data/applications" >/dev/null 2>&1 || true
  fi
}

if [ "$action" = uninstall ]; then
  stop_running
  rm -rf "$app"
  if [ "$system" = linux ]; then
    rm -f "$entry" "$icon" "$config/autostart/mcloudfast.desktop"
    rm -rf "$data/doc/mcloudfast"
    refresh_menu
  fi
  ok "$(t 'mcloudfast is removed. Your settings are kept in' 'mcloudfast kaldırıldı. Ayarlarınız burada duruyor'): $kept"
  exit 0
fi

command -v curl >/dev/null 2>&1 || [ -n "$ARCHIVE" ] || die "$(t 'curl was not found. Install it first.' 'curl bulunamadı. Önce curl kurun.')"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/mcloudfast.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' INT TERM

if [ -z "$ARCHIVE" ]; then
  # The newest release with a download for this computer, betas included, and
  # the digest GitHub recorded for it: "sha256:... https://...".
  found=$(curl -fsSL "https://api.github.com/repos/$REPO/releases?per_page=20" | tr '{},' '\n\n\n' |
    awk -F'"' -v name="/$asset" '
      $2 == "digest" { digest = $4 }
      $2 == "browser_download_url" && !done {
        if (substr($4, length($4) - length(name) + 1) == name) { print digest, $4; done = 1 }
        digest = ""
      }')
  [ -n "$found" ] || die "$(t 'No release for this computer was found.' 'Bu bilgisayar için bir sürüm bulunamadı.')"
  url=${found#* }
  tag=${url%/*}
  step "$(t 'Downloading' 'İndiriliyor'): ${tag##*/}"
  ARCHIVE="$tmp/$asset"
  curl -fL --progress-bar "$url" -o "$ARCHIVE"
  if command -v sha256sum >/dev/null 2>&1; then sum=$(sha256sum "$ARCHIVE"); else sum=$(shasum -a 256 "$ARCHIVE"); fi
  [ "sha256:${sum%% *}" = "${found%% *}" ] ||
    die "$(t 'The download is damaged. Please run the command again.' 'İndirilen dosya bozuk. Komutu tekrar çalıştırın.')"
fi

mkdir "$tmp/files"
tar -xzf "$ARCHIVE" -C "$tmp/files"
if [ "$system" = macos ]; then program="$tmp/files/mcloudfast.app/Contents/MacOS/mcloudfast"; else program="$tmp/files/mcloudfast"; fi
# Tried before anything is replaced, so a computer it cannot run on keeps
# what it has.
"$program" --version >/dev/null || die "$(t 'mcloudfast does not run on this system (see above). Linux needs glibc 2.39, as in Ubuntu 24.04; macOS needs 11 or newer.' 'mcloudfast bu sistemde çalışmıyor (yukarıya bakın). Linux için glibc 2.39 (Ubuntu 24.04 gibi), macOS için 11 veya üstü gerekir.')"

stop_running
step "$(t 'Installing...' 'Kuruluyor...')"
mkdir -p "$(dirname "$app")"
rm -rf "$app.new"
if [ "$system" = macos ]; then
  cp -R "$tmp/files/mcloudfast.app" "$app.new"
  rm -rf "$app"
else
  cp "$program" "$app.new"
  chmod 755 "$app.new"
fi
mv "$app.new" "$app"

if [ "$system" = linux ]; then
  mkdir -p "$(dirname "$entry")" "$(dirname "$icon")" "$data/doc/mcloudfast"
  cp "$tmp/files/mcloudfast.svg" "$icon"
  cp "$tmp/files/LICENSE" "$tmp/files/README.md" "$data/doc/mcloudfast/"
  cat >"$entry" <<END
[Desktop Entry]
Type=Application
Version=1.0
Name=mcloudfast
GenericName=Music Player
Comment=A native Spotify client
Exec="$app" %u
Terminal=false
Categories=AudioVideo;Audio;Player;Music;
Keywords=spotify;music;player;streaming;mcloud;
Icon=mcloudfast
StartupNotify=true
StartupWMClass=mcloudfast
MimeType=x-scheme-handler/spotify;
END
  refresh_menu
fi
ok "$(t 'mcloudfast is installed' 'mcloudfast kuruldu'): $app"

if [ ! -f "$settings" ] && [ -f "$spotifast" ]; then
  ok "$(t 'Spotifast found: mcloudfast opens with its settings. You only have to sign in once.' 'Spotifast bulundu: mcloudfast onun ayarlarıyla açılır. Yalnızca bir kez giriş yapmanız yeterli.')"
fi

if [ -n "$launch" ]; then
  if [ "$system" = macos ]; then
    open "$app"
  elif [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    nohup "$app" >/dev/null 2>&1 </dev/null &
  fi
fi
printf '    %s\n' "$(t 'To update, run the same command again.' 'Güncellemek için aynı komutu tekrar çalıştırın.')"
