<div align="center">

<img src="docs/images/logo-anime.svg" width="136" alt="Horizon logo">

# Horizon

**A fast, modular toolbar at the top of every screen, for Windows 10 and 11.**

Music, shortcuts, notifications, system stats, Claude Code sessions, weather, calendar…
in one native app that uses ~50 MB of memory and stays out of your way.

[![Release](https://img.shields.io/github/v/release/KingsRequin/horizon?style=flat-square)](https://github.com/KingsRequin/horizon/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/KingsRequin/horizon/ci.yml?branch=master&style=flat-square&label=CI)](https://github.com/KingsRequin/horizon/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows)
![Rust](https://img.shields.io/badge/Rust-Slint-orange?style=flat-square&logo=rust)

[**Download**](https://github.com/KingsRequin/horizon/releases/latest) ·
[Features](#features) ·
[Install](#install) ·
[FAQ](#faq) ·
[Français](README.md)

<img src="docs/images/hero.png" alt="A tall Horizon bar: shortcuts, microphone, system and clock in the strip; music, Claude Code, system and weather as tiles" width="100%">

</div>

> [!NOTE]
> The interface is in **French** for now. Translations are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Why Horizon?

- **Native and light.** Rust + Slint, software rendering, one process: ~50 MB of memory and
  ~1.5 % of one CPU core at rest for four bars. No Electron, no WebView.
- **Every screen gets its own bar.** It reserves its space, so maximized windows start below
  it, and hides when a window goes fullscreen.
- **Yours to arrange.** Drag widgets around, pick a style per screen, make a bar taller to show
  panels as tiles, switch layouts automatically per app.
- **Updates itself.** New versions come from GitHub Releases, checked with SHA-256 and
  installed at the next start.

## Features

**It follows the music.** While something plays, the islands light up with the bass and flash on
every kick, in the colors of the album art (the graphic style shows a spectrum). Updated at most
20 times per second, and only when something changes. Each screen has its own animations, in
*Horizon settings › Bars* or by right-clicking the bar: edges, breathing, kick wave, horizon line
or circling light for the bar; halo, aurora, spectrum, ribbon, dots or capsules for the
now-playing widget, whose progress bar can ripple with the sound.

<img src="docs/images/music.gif" alt="Bars pulsing with the music" width="100%">

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/media.png" alt="Now playing panel"></td>
<td width="33%" valign="top"><img src="docs/images/system.png" alt="System panel"></td>
<td width="33%" valign="top"><img src="docs/images/weather.png" alt="Weather panel"></td>
</tr>
<tr>
<td valign="top"><b>Now playing</b> — cover, controls, seek with the wheel, per-app volume. The
bar glows with the bass, in the colors of the album art.</td>
<td valign="top"><b>System</b> — CPU, GPU and memory as graphs or gauges, and the apps that use
them the most.</td>
<td valign="top"><b>Weather</b> — now, hour by hour and the next days, for one to three cities
(Open-Meteo, no account needed).</td>
</tr>
</table>

Hover a widget to see its panel; make a bar taller and panels become **tiles** (picture above),
or keep them in a **drawer** that drops over your windows without taking screen space (handy on
a vertical screen).
Every feature in detail (French): [docs/guide.md](docs/guide.md).

**Two styles, one per screen** — "islands" (top) or "graphic" (bottom):

<img src="docs/images/bars.png" alt="Islands and graphic styles" width="100%">

**Edit mode** — right-click a bar → *Modifier la barre*: drag widgets between zones and screens,
<kbd>+</kbd> to add one, <kbd>Ctrl</kbd>+<kbd>Z</kbd> to undo.

<img src="docs/images/edit.png" alt="Edit mode" width="100%">

**Command palette** (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>P</kbd>) — fuzzy search over your
shortcuts, Start menu apps, audio devices, timer, profiles and more. Its shortcut is left to the
game (or any fullscreen app) in the foreground.

**Widgets**

| | |
|---|---|
| 🎵 **Now playing** | Any app that talks to Windows media controls (Spotify, browsers, YouTube Music…) |
| 🚀 **Shortcuts** | Any icon (brand logos, images, app icons), a dot when the app is open, click to focus or launch |
| 🔔 **Notifications** | Windows notifications with a dynamic island, Do not disturb, mute per app |
| 📊 **System** | CPU, GPU, memory as graphs or gauges |
| 🎙️ **Microphone & audio** | Default devices, favorites, per-app volume |
| 🎧 **Headset battery** | 30+ wireless headsets read directly over HID (Logitech, SteelSeries, HyperX, Razer, Corsair, Astro, Audeze, JBL) |
| 🌤️ **Weather**, 📅 **Calendar** | Open-Meteo; any iCal address (Google, Outlook…) |
| 🪟 **Windows** | Open windows per screen; bring one to the current screen (click) or send it to another one (right-click) |
| ✨ **Suggestions** | Apps and sites you use at this time of day |
| 🤖 **Claude Code** | *Built-in module, off until enabled.* Sessions (working, waiting, permission requests), token usage, bring the terminal back |
| 📱 **Phone** | *Built-in module, off until enabled.* Your Android phone's battery on the bar, and a remote for the PC in the [Horizon Mobile](https://github.com/KingsRequin/horizon-mobile) app: playback, track, position, volume, cover art, controls on the lock screen, per-app volume, audio output, lock, do not disturb, timer, and the PC's keyboard and mouse (touchpad, text, shortcuts; off until allowed, shown on the bars) (local network, paired with a QR code) |
| 🖥️ **Servers** | *Plugin.* Hosts from `~/.ssh/config`, online status and latency, SSH in one click |
| 🌀 **[Essaim](https://github.com/KingsRequin/essaim)** | *Plugin.* Pause the music-reactive cursor and pick its preset |
| 📈 **Claude quota** | *Plugin.* Claude subscription quota: 5-hour session, week, per-model limits |

A new bar only holds the essentials: now playing, shortcuts, notifications, system, clock.
Everything else is added by you: the other widgets with <kbd>+</kbd> in edit mode; built-in
modules (to enable) and plugins from the
[library](https://github.com/KingsRequin/horizon-plugins) (one-click install) in
*Réglages d'Horizon › Plugins*.

**And also:** timer, pomodoro and stopwatch (with a floating window you can put anywhere),
alarms (a time, days of the week), a ringtone of your choice for each among some twenty,
volume and media on-screen display in place of Windows',
accent color from the wallpaper, game mode, layout profiles per app, status page that tells you
what works and what doesn't.

## Install

1. Download **`Horizon-Setup-<version>.exe`** from the [latest release](https://github.com/KingsRequin/horizon/releases/latest)
   and run it. Horizon goes to `%LOCALAPPDATA%\Programs\Horizon`, starts with Windows and
   appears in the Start menu. No administrator rights needed.
2. *(Optional)* To show other apps' notifications, turn on **developer mode** in Windows
   (Settings → System → For developers) and run the installer again.

Then right-click a bar → **Modifier la barre** to make it yours.

Uninstall from Windows Settings → Apps → Installed apps → Horizon (the wizard asks whether to
delete your settings too).

Installed from the old zip (`Installer.cmd`)? Nothing changes, updates keep coming. Running the
installer over it keeps your settings and adds Horizon to Windows' installed apps.

## FAQ

<details>
<summary><b>Windows says "Windows protected your PC".</b></summary>

Horizon is not code-signed (certificates are expensive for a free project). Click
*More info* → *Run anyway*. The source is here, and every release is built by GitHub Actions
from this repository.
</details>

<details>
<summary><b>Why does reading notifications need developer mode?</b></summary>

Windows only lets apps with a *package identity* read notifications. Horizon registers an
unsigned one, which Windows accepts in developer mode only. Details in
[docs/notifications.md](docs/notifications.md).
</details>

<details>
<summary><b>Does it change anything in my Claude Code setup?</b></summary>

If Claude Code is installed, the installer offers (ticked by default) to add Horizon's hooks to
`%USERPROFILE%\.claude\settings.json` (a backup is kept). They only report events to Horizon;
they never answer permission requests. Untick the box to skip them; uninstalling removes them.

Session tracking is a built-in module: with the hooks it is enabled (add its widget with
<kbd>+</kbd> in edit mode); without them, on a fresh install, nothing runs. Turn it on or off
in *Réglages d'Horizon › Plugins*.
</details>

<details>
<summary><b>Where are my settings?</b></summary>

`%APPDATA%\Horizon` (`layout.json`, `settings.toml`, log). Most options are in the right-click
menu of a bar → *Réglages d'Horizon*.
</details>

## Roadmap

- **Plugins** (preview, the API may still change) — widgets in their own folder (Slint
  interface + JavaScript), loaded without restarting. Install them in one click from the
  [library](https://github.com/KingsRequin/horizon-plugins) (*Réglages d'Horizon › Plugins*),
  or write your own with an AI assistant and the [guide](docs/PLUGINS.md) (in French — AI
  assistants read it fine).
- **Translations.**

## Built with Claude Code

Horizon was written entirely with [Claude Code](https://claude.com/claude-code), Anthropic's
AI coding agent. [KingsRequin](https://github.com/KingsRequin) designed it and supervised all of
it: every feature was specified, reviewed and tested on a real four-monitor setup before being
kept.

## Contributing

Bug reports and ideas: [issues](https://github.com/KingsRequin/horizon/issues). Building from
source and code layout: [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE). Bundled icons, fonts and adapted headset protocols: see
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
