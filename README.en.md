<p align="center">
  <img src="src/assets/logo.png" alt="QuotaPulse" width="100" height="100" />
</p>

<h1 align="center">QuotaPulse</h1>

<p align="center">
  <a href="README.md"><b>Tiếng Việt</b></a> • <a href="README.en.md"><b>English</b></a>
</p>

> **Disclaimer:** QuotaPulse is an independent community tool — **not affiliated with, endorsed by, or sponsored by Google LLC**.

Track usage across multiple accounts using local snapshots. The app reads usage for the signed-in **Antigravity CLI** session via the official `agy usage --json` command, shows the remaining `%` quota right in the macOS menu bar tray, and supports configurable periodic background checks. Failed reads leave saved data intact.

![Dashboard with anonymized legacy snapshots](assets/dashboard.png)

## Usage

1. Install [Antigravity CLI 1.5.22 or later](https://antigravity.google/docs/cli/commands/usage/) and sign in directly in the CLI. The IDE may use a different account. Gemini API key authentication does not support this command.
2. Click **Refresh from CLI** to refresh immediately. The app runs `agy usage --json` and saves by email. If the response omits the email, the app compares `agy login --status` before and after the reading. A session change stops the save. Enter an email only when the CLI cannot identify the account. Missing plan information leaves the previous plan unchanged. Click **View all** for the models sharing each limit.
3. Repeat step 2 after signing in to another account yourself. Other accounts use only their saved readings. The app does not switch profiles, read IDE sessions, or store OAuth tokens.
4. Under **Settings → General & Quota**, you can configure:
   - **Auto-check CLI usage:** `Off / 5m / 10m / 15m / 30m / 60m` (default `30m`).
   - **Tray reopen cooldown:** `5m / 10m / 15m` (default `5m`).
5. Choose **5H** or **Week**. The countdown uses your local clock. After a reset time passes, the percentage remains the last measured value. Missing timestamps have no countdown.
6. Search, filter, sort, label, or protect snapshots from deletion. Closing the window keeps the app in the tray (with live `%` quota in the macOS menu bar). Choose **Quit** to exit.

## Local storage

SQLite stores emails, labels, deletion protection, timestamps, and usage locally. There is no separate database encryption. Remove personal information before sharing.

- macOS · `~/Library/Application Support/QuotaPulse/snapshots.sqlite`
- Windows · `%APPDATA%/QuotaPulse/snapshots.sqlite`

When upgrading from legacy **Antigravity Switcher**, the app copies `snapshots.sqlite` and `ui-locale` once into the `QuotaPulse` directory if no database exists yet. If you previously used `v1.x`, you can manually remove any leftover OAuth entries from macOS Keychain or Windows Credential Manager — `v2.0.0` no longer stores or reads tokens.

## Install from DMG (macOS)

Download `QuotaPulse_2.0.0_aarch64.dmg` (Apple Silicon) or `QuotaPulse_2.0.0_x86_64.dmg` (Intel).

1. Open the `.dmg` file and drag **QuotaPulse** to **Applications**.
2. Eject the disk image and launch from `/Applications`.
3. On first launch, macOS Gatekeeper may block an unnotarized app. Right-click the app → **Open** → confirm **Open**.
4. If still blocked, go to **System Settings → Privacy & Security** and click **Open Anyway**, or run:

```bash
sudo xattr -rd com.apple.quarantine "/Applications/QuotaPulse.app"
```

> **Tip:** Closing the window keeps the app running in the menu bar tray. Right-click the tray icon and choose **Quit** to exit completely.

---

## Install from EXE (Windows)

Download `QuotaPulse_2.0.0_x64-setup.exe`.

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

QuotaPulse is an independent community project and is **not affiliated with, endorsed by, or sponsored by Google LLC**.
