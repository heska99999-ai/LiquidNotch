<h1 align="center">LiquidNotch</h1>

<p align="center">A liquid glass notch for Windows 11. It sits at the top of your screen, shows what you choose at a glance,<br>and opens into a full panel when you hover over it.</p>

<p align="center"><img src="docs/demo.webp" alt="LiquidNotch demo: the panel, music, notifications and alerts" width="860"><br><sub>Rendered by the app itself, with made-up data. <a href="docs/demo.mp4?raw=true">Download the 60 fps video</a></sub></p>

![The pill in different states](docs/pill.png)

![Home, the first page of the panel](docs/home.png)

| | |
|:-:|:-:|
| ![Controls](docs/controls.png) | ![Media with lyrics](docs/media.png) |
| ![System](docs/system.png) | ![Programs](docs/programs.png) |
| ![Notifications](docs/notifications.png) | ![Clipboard](docs/clipboard.png) |
| ![Timer](docs/timer.png) | ![AI agents](docs/agents.png) |

## What it does

- **Your pill, your picks.** Next to the clock you can keep up to four things, in any order: GPU and CPU temperature or load, RAM, VRAM, GPU watts, network, weather, date, AI agent usage.
- **Home.** Hover, and the first page shows those same picks in large, with graphs, plus the song that's playing. Click a card for more.
- **Controls.** Volume, mic level, audio output, per-app mixer, night light, do not disturb, stay awake, screen capture.
- **Media.** Works with anything Windows can see: Spotify, browsers, players. Optional lyrics in time with the music.
- **System.** CPU, GPU, RAM, VRAM, network and the programs using the most, which you can close from there.
- **Notifications.** Windows notifications drop down from the notch, grouped by app. Click one to open it.
- **Shelf.** Drag files onto the notch, take them back when you need them.
- **Clipboard.** The last things you copied, text and images, kept in memory only.
- **Live alerts.** New track, headphones and controllers, USB drives, finished downloads, mic or webcam in use, screenshots.
- **Games.** It gets out of the way in full screen and only drops down for alerts that matter. When you quit you get playtime and peak temperatures.
- **AI agents.** If you use [T3 Code](https://github.com/pingdotgg/t3code), see which chats are working or waiting for you, and how much of your session and weekly limits is left. The pill shows every agent you're using right now, side by side, or just the one you star. When an agent stops and needs your answer, the edge of the notch lights up and stays lit until you reply.

Real glass, too: it bends and blurs what is actually behind it, live.

## Install

1. Download the zip from [Releases](../../releases) and extract it somewhere permanent.
2. Open `LiquidNotch.exe`. A short welcome page helps you set it up.

Windows may say *"Windows protected your PC"*, because the program isn't code-signed. Choose **More info**, then **Run anyway**, or [build it yourself](#build-it-yourself).

It's a single file: no installer, no runtime, no admin rights. To remove it, turn off *Start with Windows* in the settings, quit it and delete it, along with `%LOCALAPPDATA%\LiquidNotch`.

**You need** 64-bit Windows 11, the only version it has been tested on.

| Optional | For |
|---|---|
| NVIDIA graphics card | GPU temperature, load, VRAM and watts |
| [MSI Afterburner](https://www.msi.com/Landing/afterburner) running | CPU temperature (without it you see CPU load) |
| T3 Code | AI agents |

## Using it

| Do this | To |
|---|---|
| Hover, or click if you prefer | Open the panel |
| Scroll on it | Change the volume |
| Drag a file onto it | Put it on the shelf |
| Right-click it | Settings, hide, keep open, quit |
| Open `LiquidNotch.exe` again | Open the settings |

A keyboard shortcut (`Ctrl+Alt+N` or `Win+Alt+N`) can be turned on in the settings.

![Settings](docs/settings.png)

Made for desktops first. On a laptop you also get battery level, charger alerts and an automatic power saver, all optional. The interface is in English and Italian.

## Privacy

- No account, no telemetry, no update checks.
- It goes online for two things only: the weather ([open-meteo.com](https://open-meteo.com)), once you pick a city, and lyrics ([lrclib.net](https://lrclib.net)), which are **off** until you turn them on. Lyrics send the title and artist of the song.
- Clipboard history stays in memory and is gone when you quit.
- AI usage is read from the files T3 Code already keeps on your PC. LiquidNotch never touches your accounts or tokens.

## Good to know

- It can't draw over games in *exclusive* full screen. Use borderless mode.
- The live glass costs a little GPU and CPU when things move behind it. Turn it off in *Performance* if you'd rather not.

## Build it yourself

With [Rust](https://rustup.rs) (MSVC toolchain):

```
cargo build --release
```

The program is `target\release\liquid-notch.exe`. It draws with Direct2D and Direct3D 11 directly, with no UI framework.

A heads-up if you read the code: names and comments are in Italian. Issues and pull requests in English are welcome.

## License

[MIT](LICENSE). It includes the [Inter](https://github.com/rsms/inter) typeface (SIL OFL 1.1) and [Phosphor Icons](https://github.com/phosphor-icons/homepage) (MIT).
