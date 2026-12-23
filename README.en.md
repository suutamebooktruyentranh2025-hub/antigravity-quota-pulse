<p align="center">
  <img src="src/assets/logo.png" alt="Antigravity Switcher" width="100" height="100" />
</p>

<h1 align="center">Antigravity Switcher</h1>

<p align="center">
  <a href="README.md"><b>Tiếng Việt</b></a> • <a href="README.en.md"><b>English</b></a>
</p>

A desktop manager and account switcher for **Antigravity IDE** on macOS and Windows. Monitor model quotas, check account health, and switch Google sessions cleanly from a modern Bento dashboard or the system tray (left-click to open the Dashboard, right-click to switch accounts).

![Antigravity Switcher Dashboard](assets/dashboard.png)

Prebuilt installers are available for **macOS** (DMG) and **Windows** (EXE). Sessions are synchronized directly with Antigravity IDE (`/Applications/Antigravity IDE.app` on macOS).

---

## 🌟 Key Features

* **Modern Bento Dashboard:**
  * **Active Hero Card:** Shows the account currently connected to Antigravity IDE alongside SVG quota gauges (`CircularGauge`) for each model (Gemini 4 Neon/Carbon/Hydrogen, Claude Opus/Sonnet 5.5, etc.), matching Antigravity IDE's **View Usage** (shared quota pools, `5H` and `Weekly` windows), color-coded by remaining percentage with **Resets in ...** countdowns.
  * **System Telemetry Card:** Displays live Antigravity IDE running state (`Active` / `Not running`), auto-check interval (`Xm` / `Paused` / `Off`), and total available accounts.
  * **Reserve Account Cards:** Shows 4 primary models with reset countdowns; when the current account's `5H` quota drops to critical ($\le$ 5%), a quick-switch button jumps directly to the reserve account with the highest remaining quota.
  * **Flexible Views & Smart Display:** Switch between **Grid View** and **Compact List View**, with smart email truncation and one-click copy.
* **Health & Tier Monitor:**
  * Detects plan downgrades from **PRO $\to$ FREE** (trial expiration or billing issues) and expired Google sessions (`needs_relogin`).
  * Triggers native desktop notifications, inline warning banners, and a red warning indicator on the tray icon.
* **Background IDE Account Watcher:**
  * Lightweight background check every 15 seconds. If you switch accounts directly inside Antigravity IDE, Switcher automatically detects the change, updates the UI, and notifies you.
* **Manual-First Quota Refresh & Anti-Abuse Jitter:**
  * Background auto-check is **disabled by default (manual check only)** to minimize background requests. When enabled, it only refreshes the active account while Antigravity IDE is running on a **60–120 minute** interval (default **60 min**) with **random jitter (±5 minutes)** to avoid bot-like fixed polling, and warns when `5H` quota $\le$ 5%.
  * Focusing the app window or clicking the tray icon does **not** trigger API calls; click ⟳ whenever you want fresh numbers.
  * **Offline 5H Reset Prediction:** Once the last fetched `5H` reset timestamp has passed, the app displays `~100%` marked **Est.** (Weekly windows are never estimated).
* **Smart Menu Bar / System Tray:**
  * Displays the lowest **Gemini** pool percentage in the macOS menu bar (`5H` prioritized, then `Weekly`); hover tooltip and menu list every pool with **Resets in ...** countdowns, recalculated locally every minute without API calls.
  * Updates menu items in place so the macOS menu never flickers or dismisses while open.
* **Safe Mode, Labels & Account Protection:**
  * Enforces a 60s cooldown and staggered pacing for *Refresh All*, asks confirmation before switching protected accounts (e.g., Primary / Family Manager), and warns on rapid switches (< 15 minutes). Supports custom labels and label search.
* **macOS-Style Settings (2-Column Bento):**
  * Bilingual UI (**Tiếng Việt** / **English**), Appearance (**Light** / **Dark** / **System**), **12 Theme Palettes** (Tokyo Night, Catppuccin, Nord, Dracula, GitHub, Emerald, etc.), Launch at Login, and built-in GitHub Releases updater.

---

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

No manual OAuth extraction or secret file is needed when building. At runtime, Antigravity Switcher automatically reads the desktop OAuth client directly from your installed **Antigravity IDE** (`main.js`), keeping released DMG/EXE installers completely credential-free and automatically resilient to IDE updates.

> **Note:** If a future IDE update changes its bundle structure so automatic extraction cannot locate `oauthClient.js`, you can pass `ANTIGRAVITY_OAUTH_CLIENT_ID` and `ANTIGRAVITY_OAUTH_CLIENT_SECRET` as runtime environment variables.

Then build or run in dev mode:

```bash
npm run tauri build
# or
npm run tauri dev
```

---

## Usage Guide

1. **Add an account:** Click **+ Add account** in the Telemetry card. Google Chrome opens the Google OAuth consent page; the app never asks for your password.
2. **Monitor quota:** Each model's quota appears on the Active Hero SVG gauges alongside the last fetch time and reset countdown. Auto-check runs only when enabled (60–120 min + ±5 min jitter), or click ⟳ to refresh manually. If a `5H` reset time has passed, `~100%` (`Est.`) is shown until the next refresh.
3. **Switch accounts:**
   - Click **Switch** on a reserve account card, or
   - Right-click the tray icon and select an account.
   - Switcher closes Antigravity / Antigravity IDE if running, writes the new session, and relaunches the IDE.
4. **Filter & Search:** Press `⌘F` (macOS) / `Ctrl+F` (Windows) to search by email or label, or filter by tier (`All`, `PRO`, `ULTRA`, `FREE`).
5. **Settings:** Click the gear icon ⚙ in the header to change language, Light/Dark/System mode, 12 themes, Safe Mode, and auto-check quota (disabled by default, or 60–120 minutes).

---

## Local Storage Locations

| Item | macOS | Windows |
| --- | --- | --- |
| Account metadata | `~/Library/Application Support/Antigravity Switcher` | `%APPDATA%\Antigravity Switcher` |
| App refresh tokens | macOS Keychain (`service: antigravity-switcher`) | `%APPDATA%\Antigravity Switcher\vault\*.dpapi` (Windows DPAPI) |
| Antigravity 2.29+ session | macOS Keychain (`service: gemini`, `account: antigravity`) & `~/.gemini/jetski-standalone-oauth-token` | — |
| Antigravity IDE session | SQLite `~/Library/Application Support/Antigravity IDE/User/globalStorage/state.vscdb` | SQLite `%APPDATA%\Antigravity IDE\User\globalStorage\state.vscdb` |
| UI preferences & theme | Webview `localStorage` | Webview `localStorage` |

> **Privacy note:** Deleting an account in Switcher only removes it from Switcher's local list; your active session inside Antigravity IDE remains untouched.

---

## ⚠️ Risks & Terms of Service Notice

> **Disclaimer:** This is an independent open-source tool **not** affiliated with or endorsed by Google. You are solely responsible for complying with Google / Antigravity Terms of Service.

* Rotating multiple accounts on a single machine/IP to bypass quota limits (*account pooling / quota circumvention*) or polling internal endpoints excessively can trigger automated anti-abuse flags (e.g., `403 PERMISSION_DENIED` on Antigravity services).
* Do **not** include your primary Google account or Family Manager account in frequent multi-account rotations.
* Keep **Safe Mode** enabled and leave background auto-check disabled (manual refresh only) or on a long interval (60–120 minutes).

---

## 📄 License

Released under the [MIT License](LICENSE). Provided *"AS IS"*, without warranty of any kind.
