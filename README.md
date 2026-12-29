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
- **AI agents.** If you use [T3 Code](https://github.com/pingdotgg/t3code), see which chats are working or waiting for you, and how much of your session and weekly limits is left. The pill shows every agent you're using right now, side by side, or just the one you star.
- **It lights up when an agent needs you.** When an agent stops and waits for your OK, the edge of the notch glows and stays lit until you answer. Each waiting agent gets its own row under the pill, with its name and the chat: click one to land in that chat. Works with T3 Code, the Codex app and, in the terminal, with Claude Code, Codex, Antigravity, Gemini CLI, Copilot CLI, OpenCode, Kilo Code CLI and Qwen Code. You choose which ones to connect, see [below](#agents-in-the-terminal).

Real glass, too: it bends and blurs what is actually behind it, live.

## Install

1. Download the zip from [Releases](../../releases) and extract it somewhere permanent.
2. Open `LiquidNotch.exe`. A short welcome page helps you set it up.

Windows may say *"Windows protected your PC"*, because the program isn't code-signed. Choose **More info**, then **Run anyway**, or [build it yourself](#build-it-yourself).

**Updates.** When a new version is out the notch tells you. One click on *Update* in *Settings → About* downloads it from the Releases page here, checks it against the SHA-256 GitHub publishes, swaps the file and restarts. Nothing is installed until you click. The old version waits until the new one is up and running: if that doesn't happen, it puts itself back. (From 1.1.1 or older, update by hand one last time.)

It's a single file: no installer, no runtime, no admin rights. To remove it, turn off *Start with Windows* in the settings, quit it and delete it, along with `%LOCALAPPDATA%\LiquidNotch`.

**You need** 64-bit Windows 11, the only version it has been tested on.

| Optional | For |
|---|---|
| NVIDIA graphics card | GPU temperature, load, VRAM and watts |
| [MSI Afterburner](https://www.msi.com/Landing/afterburner) running | CPU temperature (without it you see CPU load) |
| T3 Code | AI agents: chats and limits |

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

## Agents in the terminal

In *Settings → Alerts → Agents in the terminal* there is a switch for each agent found on your PC. **Antigravity CLI** starts on: it writes in the terminal's title when it needs you, so the notch only reads that and changes nothing. All the others start **off**. Turning one on adds a hook to that agent's own configuration, and turning it off takes it out again:

| Agent | Where |
|---|---|
| Claude Code, Gemini CLI, Qwen Code | `settings.json` in `.claude`, `.gemini` or `.qwen` |
| Codex | `.codex\hooks.json`. It covers the terminal and the Codex app. Codex then asks you to approve it: type `/hooks` |
| Copilot CLI | `.copilot\hooks\liquidnotch.json` |
| OpenCode, Kilo Code CLI | `plugin\liquidnotch.js` in `.config\opencode` or `.config\kilo` |

The rest of the file stays as it was, and a copy of the original is saved next to it. A file LiquidNotch can't read is left alone.

- The hook only tells the notch that a question is open. It never answers for you.
- Most agents don't say when you've answered, so the notch works it out from the session log. After you approve a command that runs for a while, the light can take about five seconds to go out.
- Clicking its row brings the terminal to the front, on the right tab if you use Windows Terminal, and the light stays on until you've answered. If the notch has no way to tell, the click turns it off. For the Codex app it opens that chat. If several are waiting, clicking the bubble opens the rows again.
- Agents running inside WSL can't be connected.
- Before you delete LiquidNotch, turn the switches off.

## Privacy

- No account, no telemetry.
- It goes online for three things only: the weather ([open-meteo.com](https://open-meteo.com)), once you pick a city; lyrics ([lrclib.net](https://lrclib.net)), which are **off** until you turn them on and send the title and artist of the song; and new versions, a look at this page on GitHub once a day, which you can turn off in *About*.
- Clipboard history stays in memory and is gone when you quit.
- AI usage is read from the files T3 Code, Claude Code and Codex already keep on your PC. LiquidNotch never touches your accounts or tokens.
- A connected terminal agent leaves the notch a note on your PC: which agent, which folder, when, and where its session log is. The note is deleted once you answer. Of the log, only the size is read.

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

[MIT](LICENSE). It includes the [Inter](https://github.com/rsms/inter) typeface (SIL OFL 1.1) and [Phosphor Icons](https://github.com/phosphor-icons/homepage) (MIT). Agent logos come from [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT); names and logos belong to their owners.
