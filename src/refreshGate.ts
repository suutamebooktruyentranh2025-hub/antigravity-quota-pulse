export type RefreshSource = "startup" | "tray" | "periodic" | "manual";

export const AUTO_REFRESH_STORAGE_KEY = "accounts_auto_refresh_minutes";
export const AUTO_REFRESH_OPTIONS = [0, 5, 10, 15, 30, 60] as const;
export type AutoRefreshMinutes = (typeof AUTO_REFRESH_OPTIONS)[number];
export const DEFAULT_AUTO_REFRESH_MINUTES: AutoRefreshMinutes = 30;

export const TRAY_COOLDOWN_STORAGE_KEY = "accounts_tray_cooldown_minutes";
export const TRAY_COOLDOWN_OPTIONS = [5, 10, 15] as const;
export type TrayCooldownMinutes = (typeof TRAY_COOLDOWN_OPTIONS)[number];
export const DEFAULT_TRAY_COOLDOWN_MINUTES: TrayCooldownMinutes = 5;

export function readAutoRefreshMinutes(raw: string | null): AutoRefreshMinutes {
  if (raw === null) {
    return DEFAULT_AUTO_REFRESH_MINUTES;
  }
  const parsed = Number(raw);
  return AUTO_REFRESH_OPTIONS.includes(parsed as AutoRefreshMinutes)
    ? (parsed as AutoRefreshMinutes)
    : DEFAULT_AUTO_REFRESH_MINUTES;
}

export function readTrayCooldownMinutes(raw: string | null): TrayCooldownMinutes {
  if (raw === null) {
    return DEFAULT_TRAY_COOLDOWN_MINUTES;
  }
  const parsed = Number(raw);
  return TRAY_COOLDOWN_OPTIONS.includes(parsed as TrayCooldownMinutes)
    ? (parsed as TrayCooldownMinutes)
    : DEFAULT_TRAY_COOLDOWN_MINUTES;
}

export function createRefreshGate() {
  let started = false;
  let running = false;
  let lastAttempt: number | undefined;
  return {
    begin(
      source: RefreshSource,
      now: number,
      periodicIntervalMs = 0,
      trayCooldownMs = DEFAULT_TRAY_COOLDOWN_MINUTES * 60_000,
    ) {
      if (running || (source === "startup" && started)) return false;
      if (source === "tray" && lastAttempt !== undefined && now >= lastAttempt && now - lastAttempt < trayCooldownMs) {
        return false;
      }
      if (source === "periodic") {
        if (periodicIntervalMs <= 0 || lastAttempt === undefined) {
          return false;
        }
        if (now >= lastAttempt && now - lastAttempt < periodicIntervalMs) {
          return false;
        }
      }
      started = true;
      running = true;
      return true;
    },
    finish(now: number) {
      running = false;
      lastAttempt = now;
    },
  };
}
