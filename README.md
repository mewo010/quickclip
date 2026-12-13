# QuickClip

QuickClip is a small Windows app. It saves the last seconds of your game to your PC, or uploads the clip and copies a link that Discord shows as a video player.

It is a tray app. It sits in the Windows tray and stays out of your way. It uses Windows Game Bar to record, so it needs very little memory and CPU.

## What it does

- Press a hotkey while you play. QuickClip asks Game Bar to save the last 30 seconds.
- A small window shows the clip. You can watch it, save it, upload it, or delete it.
- "Save to PC" copies the clip to your own folder.
- "Upload and copy link" puts the clip on catbox.moe and copies a public link.
- Discord shows a catbox `.mp4` link as a playable video, not only as text.

## Install

You need Windows 11 and the Microsoft Edge WebView2 runtime. Windows 11 already has it.

1. Open the Releases page: <https://github.com/mewo010/quickclip/releases>.
2. Download `QuickClip_0.1.0_x64-setup.exe`.
3. Run it. Windows SmartScreen may say "Windows protected your PC". Click **More info**, then **Run anyway**. The app is not signed, so SmartScreen does not know it yet.
4. Start QuickClip from the Start menu. It opens in the tray. Its icon may be hidden under the `^` arrow.

The portable file `quickclip.exe` from the build artifacts works without an install.

## Turn on Game Bar background recording

QuickClip does not record by itself. Game Bar must record in the background first.

1. Open Windows Settings.
2. Go to **Gaming**, then **Captures**.
3. Turn on **Record in the background while I'm playing a game**.
4. Set **Record the last** to 30 seconds. You can pick 60, 90 or 120 seconds too. QuickClip takes whatever Game Bar has.
5. Play a game. Press the hotkey when something good happens.

The tray menu has **Settings**. There you can check the hotkey, the save folder, and the Game Bar state.

## Use the hotkey

The default hotkey is **Ctrl+Alt+C**. You can change it in Settings, for example to `Ctrl+Shift+F9`.

On the hotkey, QuickClip sends `Win+Alt+G` to Windows. That is the Game Bar "record the last 30 seconds" shortcut. Then QuickClip waits for the new file, waits until the file stops growing, and shows it.

The main window may stay hidden. It appears when a clip is ready. The window `X` button hides it again. To stop QuickClip, use **Quit** in the tray menu.

## Where clips are saved

Game Bar saves clips in `Videos\Captures` (full path: `C:\Users\<your name>\Videos\Captures`).

"Save to PC" copies the clip to `Videos\QuickClip` with a name like `clip_2026-12-13_22-00-00.mp4`. You can pick another folder in Settings.

"Keep the original file" is on by default, so the Game Bar copy stays. Turn it off to move the clip to your folder.

## Uploads

QuickClip uploads to [catbox.moe](https://catbox.moe) with a plain multipart POST. The answer is the direct link. QuickClip copies it to your clipboard.

**The link is public.** Anyone with the link can open the video. Do not upload private things, personal talk, or anything with your real name, address or account details in it. There is no password and no delete button in QuickClip for an upload. If you need to remove a file, use the catbox.moe website.

Discord shows a catbox `.mp4` link as a video player. Paste the link in a Discord message and wait a moment.

## Known limits of Stage 1

- Game Bar background recording must be on, or no clip appears.
- 30 seconds is Game Bar's own limit by default. To get 60 seconds, change "Record the last" in Game Bar. QuickClip cannot make it longer.
- Some games and some full-screen modes do not work with Game Bar.
- The hotkey must use keys that Windows accepts, for example `Ctrl+Alt+C`.
- The app is unsigned. SmartScreen will warn you.
- Uploads go to catbox.moe only. It may be blocked in some networks.

## Build it yourself

You need Node.js and Rust.

```bash
npm install
npm run build
npx tauri build --bundles nsis
```

The GitHub Actions workflow builds a portable exe and an NSIS setup exe on every push to `main`. A `v*` tag also makes a release.

## Risks

Public links: anyone with a catbox.moe link can watch or download the clip. Uploads cannot be undone from QuickClip. Keep private moments off the internet.

## Tests

The pure logic lives in `core/`, so it builds and tests on any platform:

```bash
cd core
cargo test --lib
cargo fmt --check
```
