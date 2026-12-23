import {
  AUTO_REFRESH_STORAGE_KEY,
  TRAY_COOLDOWN_STORAGE_KEY,
  createRefreshGate,
  readAutoRefreshMinutes,
  readTrayCooldownMinutes,
  type AutoRefreshMinutes,
  type RefreshSource,
  type TrayCooldownMinutes,
} from "./refreshGate";
import { useEffectEvent, useEffect, useRef, useState } from "react";
import {
  checkForUpdates,
  deleteAccount,
  readUsage,
  saveUsage,
  type PendingUsage,
  type AccountList,
  getLaunchAtLogin,
  listAccounts,
  listenTrayReopened,
  tauriReady,
  parseCommandError,
  readAppVersion,
  setLaunchAtLogin,
  setUiLocale,
  updateAccountMeta,
  type UpdateCheckResult,
} from "./api";
import appLogo from "./assets/logo.png";
import {
  COLOR_SCHEME_STORAGE_KEY,
  readColorScheme,
  resolveColorScheme,
  type ColorScheme,
  type ResolvedScheme,
} from "./colorScheme";
import {
  countTiers,
  sortAccounts,
  visibleAccounts,
  type AccountRecord,
  type QuotaWindow,
  type SortMode,
  type TierFilter,
} from "./filterAccounts";
import {
  LOCALE_STORAGE_KEY,
  localizeHostMessage,
  readLocale,
  translate,
  type Locale,
  type MessageKey,
} from "./locale";
import { DEFAULT_THEME_PRESET, THEME_PRESET_STORAGE_KEY, readThemePreset } from "./themePresets";
import { UpdateModal } from "./UpdateModal";
import { readViewMode, VIEW_MODE_STORAGE_KEY, type ViewMode } from "./viewMode";
import { AccountGridCard, AccountListRow } from "./components/AccountCard";
import { AccountMetaModal } from "./components/AccountMetaModal";
import { ActionIcon } from "./components/ActionIcon";
import { ActiveHeroSection } from "./components/ActiveHeroSection";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { ModelsModal } from "./components/ModelsModal";
import { SettingsModal, type SettingsTab } from "./components/SettingsModal";

const SORT_MODE_STORAGE_KEY = "accounts_sort_mode";

function storedColorScheme(): ColorScheme {
  return readColorScheme(localStorage.getItem(COLOR_SCHEME_STORAGE_KEY));
}

function storedThemePreset(): string {
  return readThemePreset(localStorage.getItem(THEME_PRESET_STORAGE_KEY));
}

function storedLocale(): Locale {
  return readLocale(localStorage.getItem(LOCALE_STORAGE_KEY));
}

function storedQuotaWindow(): QuotaWindow {
  return localStorage.getItem("accounts_quota_window") === "weekly" ? "weekly" : "5h";
}

function storedSortMode(): SortMode {
  const saved = localStorage.getItem(SORT_MODE_STORAGE_KEY);
  return saved === "quota_desc" || saved === "reset_asc" ? saved : "default";
}

export function App() {
  const [accounts, setAccounts] = useState<AccountRecord[]>([]);
  const [current_account_id, setCurrentAccountId] = useState<string | null>(null);
  const [search_query, setSearchQuery] = useState("");
  const [quota_window, setQuotaWindow] = useState<QuotaWindow>(storedQuotaWindow);
  const [auto_refresh_minutes, setAutoRefreshMinutes] = useState<AutoRefreshMinutes>(() =>
    readAutoRefreshMinutes(localStorage.getItem(AUTO_REFRESH_STORAGE_KEY)),
  );
  const [tray_cooldown_minutes, setTrayCooldownMinutes] = useState<TrayCooldownMinutes>(() =>
    readTrayCooldownMinutes(localStorage.getItem(TRAY_COOLDOWN_STORAGE_KEY)),
  );
  const [tier_filter, setTierFilter] = useState<TierFilter>("ALL");
  const [sort_mode, setSortMode] = useState<SortMode>(storedSortMode);
  const [color_scheme, setColorScheme] = useState<ColorScheme>(storedColorScheme);
  const [theme_preset, setThemePreset] = useState(storedThemePreset);
  const [locale, setLocale] = useState<Locale>(storedLocale);
  const [system_dark, setSystemDark] = useState(() => window.matchMedia("(prefers-color-scheme: dark)").matches);
  const [settings_open, setSettingsOpen] = useState(false);
  const [settings_tab, setSettingsTab] = useState<SettingsTab>("general");
  const [app_version, setAppVersion] = useState<string | null>(null);
  const [delete_target, setDeleteTarget] = useState<AccountRecord | null>(null);
  const [meta_modal_account, setMetaModalAccount] = useState<AccountRecord | null>(null);
  const [saving_meta, setSavingMeta] = useState(false);
  const [launch_at_login, setLaunchAtLoginState] = useState(false);
  const [global_notice, setGlobalNotice] = useState<string | null>(null);
  const [update_info, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [checking_update, setCheckingUpdate] = useState(false);
  const [update_check_notice, setUpdateCheckNotice] = useState<string | null>(null);
  const [now_ms, setNowMs] = useState(() => Date.now());
  const [view_mode, setViewMode] = useState<ViewMode>(() => readViewMode(localStorage.getItem(VIEW_MODE_STORAGE_KEY)));
  const [hero_copied, setHeroCopied] = useState(false);
  const [models_modal_account_id, setModelsModalAccountId] = useState<string | null>(null);

  const search_input_ref = useRef<HTMLInputElement>(null);

  const [refreshGate] = useState(createRefreshGate);
  const [busy, setBusy] = useState(false);
  const [pending, setPending] = useState<PendingUsage | null>(null);
  const [email, setEmail] = useState("");
  const [saveError, setSaveError] = useState<MessageKey | null>(null);
  const [loading, setLoading] = useState(true);
  const controls_locked = busy || loading || pending !== null;

  function applyList(list: AccountList) {
    if (list.import_warning) showGlobalNotice(t("import_warning"));
    setAccounts(list.accounts);
    setCurrentAccountId(list.current_account_id);
  }

  function showGlobalNotice(message: string) {
    setGlobalNotice(message);
  }

  useEffect(() => {
    if (!global_notice) {
      return;
    }
    const timer = window.setTimeout(() => setGlobalNotice(null), 6000);
    return () => window.clearTimeout(timer);
  }, [global_notice]);

  async function onCopyHeroEmail(email: string) {
    try {
      await navigator.clipboard.writeText(email);
      setHeroCopied(true);
      setTimeout(() => setHeroCopied(false), 2000);
    } catch {}
  }


  useEffect(() => {
    void readAppVersion().then(setAppVersion);
    void getLaunchAtLogin().then(setLaunchAtLoginState);
    let active = true;
    void listAccounts().then(list => {
      if (!active) return;
      applyList(list);
      setLoading(false);
      if (tauriReady()) autoRefresh("startup");
    }).catch(() => {
      if (!active) return;
      setGlobalNotice(t("snapshot_io"));
      setLoading(false);
    });
    const listener = tauriReady() ? listenTrayReopened(() => {
      if (active) autoRefresh("tray");
    }).catch(() => undefined) : undefined;
    const tick = () => setNowMs(Date.now());
    const timer = window.setInterval(tick, 15000);
    window.addEventListener("focus", tick);
    return () => {
      active = false;
      void listener?.then(stop => stop?.());
      window.clearInterval(timer);
      window.removeEventListener("focus", tick);
    };
  }, []);

  useEffect(() => {
    const search = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "f" && !document.querySelector(".dialog-backdrop")) {
        e.preventDefault();
        search_input_ref.current?.focus();
      }
    };
    window.addEventListener("keydown", search);
    return () => window.removeEventListener("keydown", search);
  }, []);
  useEffect(() => {
    localStorage.setItem(VIEW_MODE_STORAGE_KEY, view_mode);
  }, [view_mode]);

  useEffect(() => {
    localStorage.setItem(SORT_MODE_STORAGE_KEY, sort_mode);
  }, [sort_mode]);

  useEffect(() => {
    localStorage.setItem("accounts_quota_window", quota_window);
  }, [quota_window]);

  useEffect(() => {
    localStorage.setItem(AUTO_REFRESH_STORAGE_KEY, String(auto_refresh_minutes));
  }, [auto_refresh_minutes]);

  useEffect(() => {
    localStorage.setItem(TRAY_COOLDOWN_STORAGE_KEY, String(tray_cooldown_minutes));
  }, [tray_cooldown_minutes]);

  useEffect(() => {
    if (!tauriReady() || auto_refresh_minutes <= 0) {
      return;
    }
    const timer = window.setInterval(() => {
      autoRefresh("periodic");
    }, 60_000);
    return () => window.clearInterval(timer);
  }, [auto_refresh_minutes]);

  useEffect(() => {
    const media_query = window.matchMedia("(prefers-color-scheme: dark)");
    const apply_scheme = () => {
      const next_dark = media_query.matches;
      setSystemDark(next_dark);
      document.documentElement.dataset.colorScheme = resolveColorScheme(color_scheme, next_dark);
    };
    apply_scheme();
    localStorage.setItem(COLOR_SCHEME_STORAGE_KEY, color_scheme);
    media_query.addEventListener("change", apply_scheme);
    return () => media_query.removeEventListener("change", apply_scheme);
  }, [color_scheme]);

  useEffect(() => {
    if (theme_preset === DEFAULT_THEME_PRESET) {
      delete document.documentElement.dataset.theme;
    } else {
      document.documentElement.dataset.theme = theme_preset;
    }
    localStorage.setItem(THEME_PRESET_STORAGE_KEY, theme_preset);
  }, [theme_preset]);

  useEffect(() => {
    document.documentElement.lang = locale;
    localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    void setUiLocale(locale).catch(() => setGlobalNotice(t("snapshot_io")));
  }, [locale]);

  const resolved_scheme: ResolvedScheme = resolveColorScheme(color_scheme, system_dark);
  const t = (key: MessageKey, values?: Record<string, string>) => translate(locale, key, values);
  const counts = countTiers(accounts, search_query);
  const filtered_visible = visibleAccounts(accounts, search_query, tier_filter);
  const visible = sortAccounts(filtered_visible, sort_mode, quota_window, now_ms);
  const current_account = accounts.find((a) => a.id === current_account_id);
  const models_modal_account = models_modal_account_id
    ? accounts.find((a) => a.id === models_modal_account_id) ?? null
    : null;

  const autoRefresh = useEffectEvent((source: "startup" | "tray" | "periodic") => {
    if (delete_target || meta_modal_account || saving_meta) return;
    void onReadUsage(source);
  });

  function applySavedUsage(list: AccountList, manual = true) {
    setAccounts(list.accounts);
    setCurrentAccountId(list.current_account_id);
    setNowMs(Date.now());
    setPending(null);
    if (!manual) return;
    setTierFilter("ALL");
    setSearchQuery("");
    showGlobalNotice(t("usage_saved"));
  }

  async function onReadUsage(source: RefreshSource = "manual") {
    if (source !== "startup" && controls_locked) return;
    if (!refreshGate.begin(source, Date.now(), auto_refresh_minutes * 60_000, tray_cooldown_minutes * 60_000)) return;
    const manual = source === "manual";
    const periodic = source === "periodic";
    setBusy(true);
    if (manual) setGlobalNotice(null);
    try {
      const result = await readUsage();
      if (result.kind === "saved") {
        applySavedUsage(result.list, manual);
        return;
      }
      if (periodic) return;
      if (!manual) {
        showGlobalNotice(t("manual_email_needed"));
        return;
      }
      setEmail("");
      setSaveError(null);
      setPending(result);
    } catch (error) {
      if (periodic) return;
      const code = parseCommandError(error).message;
      const known = code === "missing_cli" || code === "invalid_usage" || code === "cli_busy"
        || code === "session_changed" || code === "snapshot_io";
      showGlobalNotice(t(known ? code : "cli_failed"));
    } finally {
      refreshGate.finish(Date.now());
      setBusy(false);
    }
  }

  async function onSaveUsage() {
    if (!pending || busy) return;
    setBusy(true);
    try {
      const list = await saveUsage(pending.request, email.trim());
      applySavedUsage(list);
    } catch (error) {
      setSaveError(String(error) === "invalid_email" ? "invalid_email" : "snapshot_io");
    } finally {
      setBusy(false);
    }
  }

  async function onToggleLaunchAtLogin(enabled: boolean) {
    try {
      const stored = await setLaunchAtLogin(enabled);
      setLaunchAtLoginState(stored);
    } catch (error) {
      showGlobalNotice(localizeHostMessage(locale, parseCommandError(error).message));
    }
  }

  async function onManualCheckUpdates() {
    setCheckingUpdate(true);
    setUpdateCheckNotice(null);
    try {
      const res = await checkForUpdates();
      if (res.has_update) {
        setUpdateInfo(res);
      } else {
        setUpdateCheckNotice(t("already_latest_version"));
      }
    } catch (err) {
      setUpdateCheckNotice(String(err));
    } finally {
      setCheckingUpdate(false);
    }
  }

  async function onSaveMeta(account_id: string, label: string | null, is_protected: boolean) {
    setSavingMeta(true);
    try {
      const updated = await updateAccountMeta(account_id, label, is_protected);
      setAccounts((current) => current.map((account) => (account.id === updated.id ? updated : account)));
      setMetaModalAccount(null);
    } finally {
      setSavingMeta(false);
    }
  }

  async function onConfirmDelete() {
    if (!delete_target) {
      return;
    }
    try {
      await deleteAccount(delete_target.id);
      if (current_account_id === delete_target.id) {
        setCurrentAccountId(null);
      }
      setDeleteTarget(null);
      applyList(await listAccounts());
    } catch (error) {
      showGlobalNotice(t("snapshot_io"));
      setDeleteTarget(null);
    }
  }

  return (
    <main className="app-shell">
      <header className="app-titlebar">
        <div className="app-titlebar-brand">
          <img src={appLogo} alt="Logo" className="brand-logo-img" />
          <span className="brand-name">{t("dashboard_title")}</span>
          {app_version ? <span className="brand-version">{app_version}</span> : null}
        </div>
        <div className="app-titlebar-actions">
          <button
            className="icon-button"
            aria-label={t("settings")}
            title={t("settings")}
            onClick={() => {
              setSettingsTab("general");
              setSettingsOpen(true);
            }}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9c.3.6.9 1 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" />
            </svg>
          </button>
        </div>
      </header>

      {accounts.length > 0 ? (
        <ActiveHeroSection
          current_account={current_account}
          accounts_count={accounts.length}
          quota_window={quota_window}
          now_ms={now_ms}
          locale={locale}
          controls_locked={controls_locked}
          hero_copied={hero_copied}
          on_copy_email={(email) => void onCopyHeroEmail(email)}
          on_open_models={(account_id) => setModelsModalAccountId(account_id)}
          on_edit_meta={(account) => setMetaModalAccount(account)}
          on_refresh={() => void onReadUsage()}
          busy={busy}
        />
      ) : null}

      <header className="toolbar">
        <input
          ref={search_input_ref}
          className="search-input"
          placeholder={`${t("search_placeholder")} (⌘F)`}
          value={search_query}
          onChange={(event) => setSearchQuery(event.target.value)}
        />
        <div className="segment">
          <button
            className={quota_window === "5h" ? "segment-button active" : "segment-button"}
            onClick={() => setQuotaWindow("5h")}
          >
            5H
          </button>
          <button
            className={quota_window === "weekly" ? "segment-button active" : "segment-button"}
            onClick={() => setQuotaWindow("weekly")}
          >
            {t("week")}
          </button>
        </div>
        <div className="segment filter-segment">
          <button className={tier_filter === "ALL" ? "segment-button active" : "segment-button"} onClick={() => setTierFilter("ALL")}>
            {t("all")} <span>{counts.all_count}</span>
          </button>
          <button className={tier_filter === "PRO" ? "segment-button active" : "segment-button"} onClick={() => setTierFilter("PRO")}>
            PRO <span>{counts.pro_count}</span>
          </button>
          <button className={tier_filter === "ULTRA" ? "segment-button active" : "segment-button"} onClick={() => setTierFilter("ULTRA")}>
            ULTRA <span>{counts.ultra_count}</span>
          </button>
          <button className={tier_filter === "FREE" ? "segment-button active" : "segment-button"} onClick={() => setTierFilter("FREE")}>
            FREE <span>{counts.free_count}</span>
          </button>
        </div>
        <div className="toolbar-select-wrap">
          <select
            className="toolbar-sort-select"
            aria-label={t("sort_by")}
            value={sort_mode}
            onChange={(event) => setSortMode(event.target.value as SortMode)}
          >
            <option value="default">{t("sort_default")}</option>
            <option value="quota_desc">{t("sort_quota_desc")}</option>
            <option value="reset_asc">{t("sort_reset_asc")}</option>
          </select>
          <svg
            className="toolbar-select-chevron"
            width="14"
            height="14"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.2"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="m7 15 5 5 5-5" />
            <path d="m7 9 5-5 5 5" />
          </svg>
        </div>
        <div className="segment view-mode-segment">
          <button
            className={view_mode === "grid" ? "segment-button active" : "segment-button"}
            title={t("view_grid")}
            aria-label={t("view_grid")}
            onClick={() => setViewMode("grid")}
          >
            <ActionIcon icon_name="grid" />
          </button>
          <button
            className={view_mode === "list" ? "segment-button active" : "segment-button"}
            title={t("view_list")}
            aria-label={t("view_list")}
            onClick={() => setViewMode("list")}
          >
            <ActionIcon icon_name="list" />
          </button>
        </div>
      </header>

      {global_notice ? (
        <div className="global-notice-banner" role="status">
          <span>{global_notice}</span>
          <button
            type="button"
            className="global-notice-close"
            aria-label={t("close")}
            onClick={() => setGlobalNotice(null)}
          >
            ✕
          </button>
        </div>
      ) : null}

      {accounts.length === 0 ? (
        <section className="empty-state">
          <p>{t("empty_accounts")}</p>
          <button
            className="action-button primary"
            disabled={controls_locked}
            aria-busy={busy}
            onClick={() => void onReadUsage()}
          >
            <ActionIcon icon_name="refresh" />
            <span>{busy ? t("refreshing") : t("read_cli")}</span>
          </button>
        </section>
      ) : visible.length === 0 ? (
        <section className="empty-state">
          <p>{t("no_match")}</p>
        </section>
      ) : (
        <section className={view_mode === "list" ? "card-list" : "card-grid"}>
          {visible.map((account) =>
            view_mode === "list" ? (
              <AccountListRow
                key={account.id}
                account={account}
                is_current={account.id === current_account_id}
                controls_locked={controls_locked}
                quota_window={quota_window}
                now_ms={now_ms}
                locale={locale}
                on_edit_meta={(target) => setMetaModalAccount(target)}
                on_delete={(target) => setDeleteTarget(target)}
                on_open_models={(account_id) => setModelsModalAccountId(account_id)}
              />
            ) : (
              <AccountGridCard
                key={account.id}
                account={account}
                is_current={account.id === current_account_id}
                controls_locked={controls_locked}
                quota_window={quota_window}
                now_ms={now_ms}
                locale={locale}
                on_edit_meta={(target) => setMetaModalAccount(target)}
                on_delete={(target) => setDeleteTarget(target)}
                on_open_models={(account_id) => setModelsModalAccountId(account_id)}
              />
            ),
          )}
        </section>
      )}

      {settings_open ? (
        <SettingsModal
          settings_tab={settings_tab}
          locale={locale}
          color_scheme={color_scheme}
          resolved_scheme={resolved_scheme}
          theme_preset={theme_preset}
          quota_window={quota_window}
          auto_refresh_minutes={auto_refresh_minutes}
          tray_cooldown_minutes={tray_cooldown_minutes}
          launch_at_login={launch_at_login}
          app_version={app_version}
          checking_update={checking_update}
          update_check_notice={update_check_notice}
          on_change_tab={setSettingsTab}
          on_change_locale={setLocale}
          on_change_color_scheme={setColorScheme}
          on_change_theme_preset={setThemePreset}
          on_change_quota_window={setQuotaWindow}
          on_change_auto_refresh_minutes={setAutoRefreshMinutes}
          on_change_tray_cooldown_minutes={setTrayCooldownMinutes}
          on_toggle_launch_at_login={(enabled) => void onToggleLaunchAtLogin(enabled)}
          on_manual_check_updates={() => void onManualCheckUpdates()}
          on_close={() => setSettingsOpen(false)}
        />
      ) : null}


      {pending && (
        <div className="dialog-backdrop">
          <form className="dialog" role="dialog" aria-modal="true" aria-labelledby="snapshot-title"
            onSubmit={(e) => { e.preventDefault(); void onSaveUsage(); }}>
            <h2 id="snapshot-title">{t("save_snapshot")}</h2>
            <p className="muted">{t("assign_cli")}</p>
            <label>
              {t("cli_email")}
              <input className="search-input meta-input" type="email" required autoFocus
                value={email} autoComplete="off"
                onChange={e => setEmail(e.target.value)} />
            </label>
            {saveError && <p className="error-text" role="alert">{t(saveError)}</p>}
            <div className="dialog-actions">
              <button type="button" className="action-button" disabled={busy} onClick={() => setPending(null)}>{t("cancel")}</button>
              <button type="submit" className="action-button primary" disabled={busy || !email.trim()}>{t("save")}</button>
            </div>
          </form>
        </div>
      )}

      {delete_target ? (
        <ConfirmDialog
          title={t("delete_title", { email: delete_target.email })}
          body={t("delete_help")}
          confirm_label={t("delete")}
          cancel_label={t("cancel")}
          confirm_tone="danger"
          on_confirm={() => void onConfirmDelete()}
          on_cancel={() => setDeleteTarget(null)}
        />
      ) : null}

      {meta_modal_account ? (
        <AccountMetaModal
          account={meta_modal_account}
          locale={locale}
          saving={saving_meta}
          on_save={onSaveMeta}
          on_close={() => setMetaModalAccount(null)}
        />
      ) : null}

      {models_modal_account ? (
        <ModelsModal
          account={models_modal_account}
          quota_window={quota_window}
          now_ms={now_ms}
          locale={locale}
          on_close={() => setModelsModalAccountId(null)}
        />
      ) : null}

      {update_info && update_info.has_update ? (
        <UpdateModal update_info={update_info} locale={locale} onClose={() => setUpdateInfo(null)} />
      ) : null}
    </main>
  );
}
