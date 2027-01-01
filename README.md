<p align="center"><img src="docs/icon.png" alt="" width="88"></p>

<h1 align="center">LiquidNotch</h1>

<p align="center"><b>Your AI agents, your music and your PC, in one piece of liquid glass.</b><br>A notch for Windows 11 that stays out of your way until you need it.</p>

<p align="center"><a href="../../releases/latest/download/LiquidNotch.zip"><b>Download for Windows 11</b></a> &nbsp;·&nbsp; <a href="#what-it-does">What it does</a> &nbsp;·&nbsp; <a href="#using-it">Using it</a> &nbsp;·&nbsp; <a href="#privacy">Privacy</a> &nbsp;·&nbsp; <a href="#credits">Credits</a></p>

<p align="center"><a href="docs/demo.mp4?raw=true"><img src="docs/demo.webp" alt="LiquidNotch demo: a bubble for each AI agent, answering Claude from the notch, then the panel, music and notifications" width="860"></a><br><sub>Drawn by the app itself, with made-up data. <a href="docs/demo.mp4?raw=true">Download it in 60 fps</a></sub></p>

<p align="center">Free and open source &nbsp;·&nbsp; One file, no installer &nbsp;·&nbsp; No account, no telemetry</p>

## Your AI agents, always in sight

Running Claude, Codex or Gemini side by side? You don't have to keep checking on them.

![Bubbles next to the pill: one agent working, one finished, one waiting for you](docs/bubbles.png)

**A bubble for each agent**, right next to the pill, with its own logo:

| The bubble | Means |
|---|---|
| A ring going round | It's working |
| Amber, with a **?** | It stopped and needs you. The whole notch glows until you answer, and after a minute it tells you how long it's been waiting |
| A green dot | It's done, and you haven't opened that chat yet. The dot leaves when you do |
| A red dot | It stopped with an error |

Point at a bubble and the pill tells you which chat it is and for how long. Click it and you're in that chat.

![Answering Claude from the notch: Allow or Deny a command, or pick an answer](docs/answer.png)

Or set a shortcut and skip the mouse: it takes you to the agent that needs you, and again to the next one.

**Answer without switching window.** When Claude Code wants to run a command, change a file or ask you something, you read it right there and press **Allow**, **Deny** or one of the answers. It works in the terminal and inside [T3 Code](https://github.com/pingdotgg/t3code), and you can turn it on for Codex too. You can only say yes to what you can read in full: anything too long to show sends you to the chat.

| | T3 Code | In the terminal |
|---|---|---|
| Waiting for you | Every agent | Claude Code, Codex (and its app), Antigravity, Gemini CLI, Copilot CLI, OpenCode, Kilo Code CLI, Qwen Code |
| Answer from the notch | Claude Code | Claude Code, Codex if you turn it on |
| Working, finished, not opened yet | Every agent | |

[OpenBot](https://openbot.run) agents get their bubbles too, once you turn it on in *Settings → Alerts*.

You choose which terminal agents to connect: see [below](#agents-in-the-terminal). No agents? Nothing here shows up, and the rest is all yours.

## The rest of it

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
- **Home.** Open it, and the first page shows those same picks in large, with graphs, plus the song that's playing. Click a card for more.
- **Controls.** Volume, mic level, audio output, per-app mixer, night light, do not disturb, stay awake, screenshots.
- **Copy text from anything.** Draw a box on the screen and the text inside is on your clipboard: pictures, videos, apps that won't let you select. Windows reads it, on your PC.
- **Media.** Works with anything Windows can see: Spotify, browsers, players. Optional lyrics in time with the music.
- **System.** CPU, GPU, RAM, VRAM, network and the programs using the most, which you can close from there.
- **Timer.** Turn the ring, or type `20 pizza` or `18:30 call` and press Enter. When time's up, the notch tells you what it was for.
- **Downloads.** A bubble while files come down, with size and speed when you point at it. Click it to find the file.
- **Notifications.** Windows notifications drop down from the notch, grouped by app. Click one to open it, drag it sideways to throw it away. Missed some? The bell in the panel keeps count, and so does a bubble next to the pill.
- **Clicks that go to the right place.** The song opens its player or its browser tab, a program opens its window, "mic in use" opens the app that's using it.
- **Shelf.** Drag files onto the notch, take them back when you need them.
- **Clipboard.** The last things you copied, text and images, kept in memory only.
- **Live alerts.** New track, headphones and controllers, USB drives, finished downloads, mic or webcam in use, screenshots.
- **Games.** It gets out of the way in full screen and only drops down for alerts that matter. Need it anyway? Press the Windows key and move to the notch, or `Ctrl+Alt+N` to open it right away: change the volume, move the pointer off, and you're back in the game. Over a video, just push the pointer to the top center. When you quit you get playtime and peak temperatures.
- **Out of the way, if you want.** It can step aside when a window is maximized or snapped under it, or show on the desktop only. Alerts still drop down, and pushing the pointer to the top center brings it back. Off by default, in *Settings → Appearance*.
- **AI limits.** How much of your session and weekly limits is left, for Claude Code and Codex, plus everything you use in T3 Code. The pill shows every agent you're using right now, side by side, or just the one you star.
- **Your size, your screen.** The pill and the panel each have their own size. With more than one monitor, pick one or let the notch follow the mouse: push the pointer against the top of another screen and it comes over.
- **As much or as little as you like.** Start from *Essential* or *Complete*, then switch single things on and off. The settings have a search box.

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
| [OpenBot](https://openbot.run) | Its agents as bubbles |

## Using it

| Do this | To |
|---|---|
| Rest the mouse on it, or click | Open the panel |
| Point at a bubble | See what it is |
| Click a bubble or an alert | Go straight there |
| Click the bell, the time or the date | Notifications |
| Scroll on it | Change the volume |
| Drag a file onto it | Put it on the shelf |
| Drag a notification sideways | Throw it away |
| Drag the timer's ring | Set the minutes |
| Right-click it | Settings, hide, keep open, quit |
| Open `LiquidNotch.exe` again | Open the settings |

Just passing over it doesn't open it, so you can reach a bubble or an alert without the panel getting in the way.

Keyboard shortcuts, off until you pick one in *Settings → General*: open the panel (`Ctrl+Alt+N` or `Win+Alt+N`), notifications (`Ctrl+Alt+M` or `Win+Alt+J`), copy text from the screen (`Ctrl+Alt+T` or `Win+Alt+C`), mute the microphone (`Ctrl+Alt+V` or `Win+Alt+V`), go to the agent that needs you (`Ctrl+Alt+A` or `Win+Alt+A`).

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

- The hook tells the notch that a question is open and what it says. The only answers it gives are the buttons you press. Turn off *Answer from the notch* and it just tells you.
- With **Claude Code** the question is open in the notch and in its own window at the same time: answer wherever you like. Sessions that were already open when you connected it, or updated, need a restart.
- **Codex** is different: while the notch waits, Codex doesn't show its own question. That's why it has its own switch, *Answer Codex too*, which starts off, and gives up after 25 seconds.
- Most agents don't say when you've answered, so the notch works it out from the session log. After you approve a command that runs for a while, the light can take about five seconds to go out.
- Clicking its row brings the terminal to the front, on the right tab if you use Windows Terminal, and the light stays on until you've answered. If the notch has no way to tell, the click turns it off. For the Codex app it opens that chat. If you can answer from the notch, clicking its bubble brings the question back.
- Agents running inside WSL can't be connected.
- Before you delete LiquidNotch, turn the switches off.

## Privacy

- No account, no telemetry.
- It goes online for three things only: the weather ([open-meteo.com](https://open-meteo.com)), once you pick a city; lyrics ([lrclib.net](https://lrclib.net)), which are **off** until you turn them on and send the title and artist of the song; and new versions, a look at this page on GitHub once a day, which you can turn off in *About*.
- The downloads bubble only looks at names and sizes in your Downloads folder.
- Clipboard history stays in memory and is gone when you quit.
- AI usage is read from the files T3 Code, Claude Code and Codex already keep on your PC. LiquidNotch never touches your accounts.
- A connected terminal agent leaves the notch a note on your PC: which agent, which folder, when, where its session log is, and what it's asking, so you can read it in the notch. The note is deleted once you answer. Of the log, only the size is read.
- Which T3 Code chats are working, finished or waiting comes from the database it keeps on your PC, which LiquidNotch only reads.
- OpenBot is **off** until you turn it on. Then LiquidNotch asks OpenBot, on your PC, for the list of agents and how they're doing, and nothing else. That takes the key OpenBot leaves in its own folder: it's read each time, sent only to OpenBot on this PC, and never saved.
- Text copied from the screen is read by Windows on your PC. The picture is never saved or sent anywhere.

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

## Credits

LiquidNotch is built on other people's work. Thank you to:

- [Inter](https://github.com/rsms/inter) by Rasmus Andersson, the typeface (SIL OFL 1.1).
- [Phosphor Icons](https://github.com/phosphor-icons/homepage), the icons (MIT).
- [Lobe Icons](https://github.com/lobehub/lobe-icons), the agents' logos (MIT). Names and logos belong to their owners, who have nothing to do with this project.
- [Open-Meteo](https://open-meteo.com), the weather data ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), with city names from [GeoNames](https://www.geonames.org). The notch rounds the numbers and draws its own icons.
- [LRCLIB](https://lrclib.net), the lyrics.
- [Inigo Quilez](https://iquilezles.org/articles/smin/index.htm), for the smooth minimum that makes the glass melt together, and Jorge Jimenez, for the noise that keeps its gradients clean.
- The authors of the Rust libraries inside the program. The full list, with every licence, is in [Librerie-LICENZA.txt](risorse/Librerie-LICENZA.txt).

[Boring Notch](https://github.com/TheBoredTeam/boring.notch) for Mac and [Dynamic Island for Windows](https://github.com/Fuwni/dynamic-island-windows) were good places to look for ideas. So were [Bencho](https://bencho.dev) by Lorenzo Cabra (rows you swipe away, a timer you turn, sliders that stretch), [NumberFlow](https://number-flow.barvian.me) by Maxwell Barvian (which way digits roll), [affectUI](https://affectui.com) (how long an agent has been waiting) and [transitions.dev](https://transitions.dev) by Jakub Antalik (how motion should start and stop). No code comes from any of them.

The same credits are in the app, under *Settings → About → Credits and licenses*, and in the `Licenses` folder of the download.

## License

[MIT](LICENSE) for LiquidNotch's own code. What's listed above keeps its own licence.
