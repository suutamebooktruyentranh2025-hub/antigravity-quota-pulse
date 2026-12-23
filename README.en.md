<p align="center">
  <img src="src/assets/logo.png" alt="Antigravity Switcher" width="100" height="100" />
</p>

<h1 align="center">Antigravity Switcher</h1>

<p align="center">
  <a href="README.md"><b>Tiếng Việt</b></a> • <a href="README.en.md"><b>English</b></a>
</p>

Track multiple accounts using local snapshots. The app reads usage for the signed-in **Antigravity CLI** session once at startup. Restoring a hidden window from the menu bar refreshes usage if at least 5 minutes have passed since the last attempt. There is no polling. Failed reads leave saved data intact.

![Dashboard with anonymized legacy snapshots](assets/dashboard.png)

## Usage

1. Install [Antigravity CLI 1.5.22 or later](https://antigravity.google/docs/cli/commands/usage/) and sign in directly in the CLI. The IDE may use a different account. Gemini API key authentication does not support this command.
2. Click **Refresh from CLI** to refresh immediately, even within the 5-minute cooldown. The app runs `agy usage --json` once and saves by email. If the response omits the email, the app compares `agy login --status` before and after the reading. A session change stops the save. Enter an email only when the CLI cannot identify the account. Missing plan information leaves the previous plan unchanged. Click **View all** for the models sharing each limit.
3. Repeat step 2 after signing in to another account yourself. Other accounts use only their saved readings. The app does not switch profiles, read IDE sessions or store OAuth tokens.
4. Choose **5H** or **Week**. The countdown uses your local clock. After a reset time passes, the percentage remains the last measured value. Missing timestamps have no countdown. The CLI may report group limits instead of individual models as shown in older snapshots.
5. Search, filter, sort, label or protect snapshots from deletion. Closing the window keeps the app in the tray. Choose **Quit** to exit.

## Local storage

SQLite stores emails, labels, deletion protection, timestamps and usage locally. There is no separate database encryption. Remove personal information before sharing.

- macOS · `~/Library/Application Support/Antigravity Switcher/snapshots.sqlite`
- Windows · `%APPDATA%/Antigravity Switcher/snapshots.sqlite`

On first launch the app imports selected fields from legacy JSON once. Unreadable records are skipped with a warning. Older data and previously saved credentials remain untouched. Deleting a snapshot affects only SQLite. Quit any older version, including its tray process, before running this version.

These instructions apply to the current source. Older release packages may still switch sessions.

## Install from DMG (macOS)

Download `Antigravity Switcher_1.1.0_aarch64.dmg` (Apple Silicon) or `Antigravity Switcher_1.1.0_x86_64.dmg` (Intel).

1. Open the `.dmg` file and drag **Antigravity Switcher** to **Applications**.
2. Eject the disk image and launch from `/Applications`.
3. On first launch, macOS Gatekeeper may block an unnotarized app. Right-click the app → **Open** → confirm **Open**.
4. If still blocked, go to **System Settings → Privacy & Security** and click **Open Anyway**, or run:

```bash
sudo xattr -rd com.apple.quarantine "/Applications/Antigravity Switcher.app"
```

> **Tip:** Closing the window keeps the app running in the menu bar tray. Right-click the tray icon and choose **Quit** to exit completely.

---

## Install from EXE (Windows)

Download `Antigravity Switcher_1.1.0_x64-setup.exe`.

1. Run `setup.exe`.
2. If Windows SmartScreen appears, click **More info** → **Run anyway**.
3. Follow the installer wizard. The app will appear in the Start Menu and System Tray.

---

## Build from Source

In the project root on either OS:

```bash
npm install
```

Then build or run in dev mode:

```bash
npm run tauri build
# or
npm run tauri dev
```

---

## 📄 License

Released under the [MIT License](LICENSE). Provided *"AS IS"*, without warranty of any kind.
