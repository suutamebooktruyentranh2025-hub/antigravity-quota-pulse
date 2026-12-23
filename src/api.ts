import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { visibleAppVersion } from "./appVersion";
import type { AccountRecord } from "./filterAccounts";

export interface AccountList {
  import_warning?: boolean;
  accounts: AccountRecord[];
  current_account_id: string | null;
}

export interface CommandError {
  code: string;
  message: string;
}

function previewIso(offsetMs: number): string {
  return new Date(Date.now() + offsetMs).toISOString();
}

const sample_accounts: AccountRecord[] = [
  {
    id: "sample-1",
    email: "•••••••••••",
    tier: "PRO",
    quota: [
      { model_name: "Gemini 3 Flash", window: "5h", percent_remaining: 100, reset_at: previewIso(-15 * 60_000), pool_group: "Gemini" },
      { model_name: "Gemini 3.1 Pro", window: "5h", percent_remaining: 100, reset_at: previewIso(-15 * 60_000), pool_group: "Gemini" },
      { model_name: "Claude Opus 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Claude Sonnet 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Gemini 3.1 Pro", window: "weekly", percent_remaining: 92, reset_at: previewIso(5 * 24 * 3600_000), pool_group: "Gemini" },
    ],
    quota_refreshed_at: previewIso(-6 * 3600_000),
    created_at: previewIso(-7 * 24 * 3600_000),
    last_used_at: null,
    label: null,
    protected: false,
  },
  {
    id: "sample-2",
    email: "•••••••••••",
    tier: "PRO",
    quota: [
      { model_name: "Gemini 3 Flash", window: "5h", percent_remaining: 95, reset_at: previewIso(116 * 60_000), pool_group: "Gemini" },
      { model_name: "Gemini 3.1 Pro", window: "5h", percent_remaining: 95, reset_at: previewIso(116 * 60_000), pool_group: "Gemini" },
      { model_name: "Claude Opus 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Claude Sonnet 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Gemini 3.1 Pro", window: "weekly", percent_remaining: 84, reset_at: previewIso(4 * 24 * 3600_000), pool_group: "Gemini" },
    ],
    quota_refreshed_at: previewIso(-2 * 3600_000),
    created_at: previewIso(-10 * 24 * 3600_000),
    last_used_at: null,
    label: null,
    protected: false,
  },
  {
    id: "sample-3",
    email: "•••••••••••",
    tier: "PRO",
    quota: [
      { model_name: "Gemini 3 Flash", window: "5h", percent_remaining: 100, reset_at: previewIso(185 * 60_000), pool_group: "Gemini" },
      { model_name: "Gemini 3.1 Pro", window: "5h", percent_remaining: 100, reset_at: previewIso(185 * 60_000), pool_group: "Gemini" },
      { model_name: "Claude Opus 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Claude Sonnet 4.6", window: "5h", percent_remaining: 100, reset_at: "", pool_group: "Claude & GPT" },
      { model_name: "Gemini 3.1 Pro", window: "weekly", percent_remaining: 88, reset_at: previewIso(6 * 24 * 3600_000), pool_group: "Gemini" },
    ],
    quota_refreshed_at: previewIso(-60 * 60_000),
    created_at: previewIso(-14 * 24 * 3600_000),
    last_used_at: null,
    label: null,
    protected: true,
  },
];

let preview_launch_at_login = false;
let preview_accounts = sample_accounts;
let preview_current_id: string | null = "sample-3";

export function tauriReady(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function parseCommandError(error: unknown): CommandError {
  const raw = String(error);
  try {
    const parsed = JSON.parse(raw) as CommandError;
    if (parsed && typeof parsed.message === "string") {
      return parsed;
    }
  } catch {
    // Plain string errors from the host stay as-is.
  }
  return { code: "error", message: raw };
}

export async function readAppVersion(): Promise<string | null> {
  if (!tauriReady()) {
    return "2.0.0";
  }
  try {
    return visibleAppVersion(await getVersion());
  } catch {
    return null;
  }
}

export async function setUiLocale(locale: string): Promise<void> {
  if (!tauriReady()) {
    return;
  }
  await invoke("set_ui_locale", { locale });
}

export async function listAccounts(): Promise<AccountList> {
  if (!tauriReady()) {
    return { accounts: preview_accounts, current_account_id: preview_current_id };
  }
  return invoke<AccountList>("list_accounts");
}


export type PendingUsage = { kind: "needs_email"; request: string };
export type RefreshResult = { kind: "saved"; list: AccountList } | PendingUsage;

export async function readUsage(): Promise<RefreshResult> {
  if (!tauriReady()) throw "missing_cli";
  return invoke("read_usage");
}

export function saveUsage(request: string, email: string): Promise<AccountList> {
  return invoke("save_usage", { request, email });
}

export async function deleteAccount(account_id: string): Promise<void> {
  if (!tauriReady()) {
    preview_accounts = preview_accounts.filter((account) => account.id !== account_id);
    if (preview_current_id === account_id) {
      preview_current_id = null;
    }
    return;
  }
  return invoke("delete_account", { accountId: account_id });
}

export async function updateAccountMeta(
  account_id: string,
  label: string | null,
  is_protected: boolean,
): Promise<AccountRecord> {
  if (!tauriReady()) {
    const clean = label?.trim() || null;
    preview_accounts = preview_accounts.map((account) =>
      account.id === account_id ? { ...account, label: clean, protected: is_protected } : account,
    );
    const updated = preview_accounts.find((account) => account.id === account_id);
    if (!updated) {
      throw new Error("Không thấy tài khoản.");
    }
    return updated;
  }
  return invoke<AccountRecord>("update_account_meta", {
    accountId: account_id,
    label,
    protected: is_protected,
  });
}

export async function getLaunchAtLogin(): Promise<boolean> {
  if (!tauriReady()) {
    return preview_launch_at_login;
  }
  return invoke<boolean>("get_launch_at_login");
}

export async function setLaunchAtLogin(enabled: boolean): Promise<boolean> {
  if (!tauriReady()) {
    preview_launch_at_login = enabled;
    return preview_launch_at_login;
  }
  return invoke<boolean>("set_launch_at_login_enabled", { enabled });
}

export interface UpdateCheckResult {
  has_update: boolean;
  current_version: string;
  remote_version: string;
  download_url: string | null;
  file_name: string | null;
  file_size: number | null;
  changelog: string;
  release_date: string;
  release_url: string;
}

export interface UpdateProgress {
  percent: number;
  downloaded: number;
  total: number;
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  if (!tauriReady()) {
    return {
      has_update: false,
      current_version: "0.1.2",
      remote_version: "0.1.2",
      download_url: null,
      file_name: null,
      file_size: null,
      changelog: "",
      release_date: "",
      release_url: "",
    };
  }
  return invoke<UpdateCheckResult>("check_for_updates");
}

export async function downloadUpdate(
  downloadUrl: string,
  fileName: string,
): Promise<string> {
  if (!tauriReady()) {
    return "/tmp/preview-installer.dmg";
  }
  return invoke<string>("download_update", {
    downloadUrl,
    fileName,
  });
}

export async function installUpdateAndRelaunch(filePath: string): Promise<void> {
  if (!tauriReady()) {
    return;
  }
  return invoke("install_update_and_relaunch", { filePath });
}

export async function listenUpdateProgress(
  handler: (progress: UpdateProgress) => void,
): Promise<UnlistenFn> {
  if (!tauriReady()) {
    return () => {};
  }
  return listen<UpdateProgress>("update-progress", (event) => handler(event.payload));
}

export async function listenTrayReopened(handler: () => void): Promise<UnlistenFn> {
  return listen("tray-reopened", handler);
}
