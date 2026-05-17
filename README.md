# wifi-quiet

> One click to stop Windows from spiking your pings every 60 seconds.

<!-- TODO: replace with ScreenToGif recording -->
<!-- ![demo GIF](docs/demo.gif) -->

---

## The Problem

My home network has clean fiber. Speedtest shows 200ms baseline pings. Gaming sessions were fine — except for a 50–200ms spike every 60–90 seconds, like clockwork, regardless of load.

After ruling out the router, ISP, and adapter driver, I landed on **WLAN AutoConfig**: Windows' background service that periodically scans for nearby WiFi networks, even while connected. Each scan briefly stalls the radio's airtime. On modern WiFi 6/7 adapters paired with older WiFi 5 access points, the stall is measurable.

The fix is one command:

```powershell
netsh wlan set autoconfig enabled=no interface="Wi-Fi"
```

The problems with that command:

- Requires admin rights every time
- Doesn't surface anywhere in the Windows UI
- Has to be reverted manually when you travel and need to discover new networks
- Resets silently on some adapter driver updates

**wifi-quiet** wraps this toggle in a system tray icon you can click.

---

## Install

> **Windows SmartScreen warning:** The binary is unsigned (see [Why no signing?](#why-no-code-signing)). Click **"More info" → "Run anyway"** on first launch.

1. Download `wifi-quiet.exe` from [Releases](https://github.com/alvintheofilus/wifi-quiet/releases/latest)
2. Double-click → approve the UAC prompt (admin required to modify WLAN settings)
3. Tray icon appears — red dot means autoconfig is currently **disabled**, green dot means **enabled**

That's it. No installer, no runtime, no dependencies.

---

## Usage

| Action | Result |
|---|---|
| Left-click tray icon | Toggle autoconfig on/off |
| Right-click tray icon | Open menu |
| Menu → Toggle | Same as left-click |
| Menu → Start with Windows | Auto-launch at login |
| Menu → Quit | Exit (autoconfig state is not changed on quit) |

A Windows toast notification confirms each successful toggle, or shows an error if `netsh` fails.

### Verifying the fix

To confirm autoconfig is actually disabled:

```powershell
netsh wlan show settings
```

Look for `Allow software to use wlan` — when disabled, background scans stop.

To observe the spike reduction, run a continuous ping before and after toggling:

```powershell
ping -t 8.8.8.8
```

---

## How It Works

```
tray click
    │
    ▼
read current state  ──  netsh wlan show settings
    │
    ▼
flip state          ──  netsh wlan set autoconfig enabled=no/yes interface="Wi-Fi"
    │
    ▼
update tray icon + fire toast notification
```

Single process. No background daemon. No IPC. No network requests ever.

The app reads live state from `netsh` on launch — it doesn't store its own copy. Whatever Windows says is the truth.

**Privilege model (v0.1):** The binary embeds a UAC manifest with `requireAdministrator`. One UAC prompt at launch, then silent admin for the session. v0.2 will migrate auto-start to Task Scheduler to eliminate the UAC prompt at boot.

---

## Known Limitations

| Limitation | Detail |
|---|---|
| UAC prompt at every launch | Accepted v0.1 trade-off; resolved in v0.2 via Task Scheduler |
| Hardcoded interface name `"Wi-Fi"` | Works for most Windows machines; if your adapter is named differently, build from source and edit `wifi.rs` |
| Windows only | The problem is Windows-specific; macOS and Linux network stacks don't have this behavior |
| x64 only | ARM64 deferred to a later release |
| Unsigned binary | See [Why no signing?](#why-no-code-signing) |

---

## Build From Source

Requires: [Rust stable](https://rustup.rs/), [Tauri CLI v2](https://tauri.app/start/prerequisites/)

```powershell
git clone https://github.com/alvintheofilus/wifi-quiet
cd wifi-quiet
cargo tauri build
```

Output: `src-tauri/target/release/wifi-quiet.exe`

To lint before building:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

---

## Why No Code Signing?

Code signing certificates cost $200–400/year. This is a personal utility and portfolio project — the audience is either power users (who can click past SmartScreen) or engineers reading the code (who don't download the binary). The source is fully auditable here; there are no surprises.

If this ever gets meaningful user traction, signing becomes worth revisiting.

---

## Roadmap

**v0.1** (current) — Core toggle, auto-start, UAC at every launch  
**v0.2** (next) — Migrate auto-start to Task Scheduler; silent boot, no UAC prompt after first setup  
**v0.3+** — Not planned. The project is considered done at v0.2.

---

## License

MIT — see [LICENSE](LICENSE)
