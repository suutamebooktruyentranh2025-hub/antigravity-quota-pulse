import { CircularGauge } from "../CircularGauge";
import {
  formatResetLabel,
  isAccountCritical,
  primaryRowsForWindow,
  rowsForWindow,
  modelNames,
  type AccountRecord,
  type QuotaWindow,
} from "../filterAccounts";
import { translate, type Locale } from "../locale";
import { ActionIcon } from "./ActionIcon";
import { QuotaFetchedLabel } from "./QuotaFetchedLabel";

interface ActiveHeroSectionProps {
  current_account: AccountRecord | undefined;
  accounts_count: number;
  quota_window: QuotaWindow;
  now_ms: number;
  locale: Locale;
  controls_locked: boolean;
  busy: boolean;
  on_refresh: () => void;
  hero_copied: boolean;
  on_copy_email: (email: string) => void;
  on_open_models: (account_id: string) => void;
  on_edit_meta: (account: AccountRecord) => void;
}

export function ActiveHeroSection({
  current_account,
  accounts_count,
  quota_window,
  now_ms,
  locale,
  controls_locked,
  busy,
  on_refresh,
  hero_copied,
  on_copy_email,
  on_open_models,
  on_edit_meta,
}: ActiveHeroSectionProps) {
  const t = (key: Parameters<typeof translate>[1], values?: Record<string, string>) =>
    translate(locale, key, values);
  const current_rows = current_account ? rowsForWindow(current_account, quota_window, now_ms) : [];
  const current_primary_rows = current_account
    ? primaryRowsForWindow(current_account, quota_window, 4, now_ms)
    : [];
  const is_current_critical = current_account ? isAccountCritical(current_account, now_ms) : false;
  return (
    <section className="bento-hero-grid" aria-label="Bento Hero Dashboard">
      {current_account ? (
        <article className="bento-tile bento-active-tile" aria-label={t("latest_snapshot")}>
          <div className="bento-tile-head">
            <div className="bento-active-info">
              <div className="bento-status-row">
                <span className="bento-status-pill">
                  {t("latest_snapshot")}
                </span>
                {current_account.tier ? (
                  <span className={`tier-badge ${current_account.tier.toLowerCase()}`}>
                    {current_account.tier === "FREE" ? "FREE" : current_account.tier}
                  </span>
                ) : null}
                {current_account.label ? (
                  <span className="account-label-badge">{current_account.label}</span>
                ) : null}
                {current_account.protected ? (
                  <span className="protected-badge" title={t("protected_account")}>
                    🛡️ {t("protected_badge")}
                  </span>
                ) : null}
                {is_current_critical ? (
                  <span className="bento-health-badge">⚠️ {t("needs_attention")}</span>
                ) : null}
              </div>
              <div className="bento-title-row">
                <h1 className="bento-email">{current_account.email}</h1>
                <button
                  type="button"
                  className="bento-copy-btn"
                  title={hero_copied ? t("copied_email") : t("copy_email")}
                  aria-label={t("copy_email")}
                  onClick={() => on_copy_email(current_account.email)}
                >
                  <ActionIcon icon_name={hero_copied ? "check" : "copy"} />
                </button>
                <button
                  type="button"
                  className="bento-copy-btn"
                  title={t("edit_account_meta")}
                  aria-label={t("edit_account_meta")}
                  disabled={controls_locked}
                  onClick={() => on_edit_meta(current_account)}
                >
                  <ActionIcon icon_name="tag" />
                </button>
              </div>
              <div className="bento-meta-row">
                <QuotaFetchedLabel iso={current_account.quota_refreshed_at} now_ms={now_ms} locale={locale} />
              </div>
            </div>
          </div>

          <div className="bento-banners">
            {is_current_critical ? (
              <div className="critical-quota-banner" role="alert">
                <div className="critical-quota-text">
                  <span className="critical-quota-icon">🚨</span>
                  <span>{t("quota_critical_warning")}</span>
                </div>
              </div>
            ) : null}
          </div>

          {current_primary_rows.length === 0 ? (
            <p className="bento-no-quota">{t("no_quota")}</p>
          ) : (
            <>
              <div className="bento-gauges-row">
                {current_primary_rows.map((row) => {
                  const reset_status = formatResetLabel(row.reset_at, now_ms, t("unknown_reset"));
                  const reset_text = row.reset_passed
                    ? t("elapsed_reset")
                    : reset_status.is_countdown
                      ? t("resets_in_short", { time: reset_status.text })
                      : reset_status.text;
                  return (
                    <CircularGauge
                      key={`bento-hero-${row.model_name}-${row.window}-${row.reset_at}`}
                      model_name={row.model_name}
                      percent={row.percent_remaining}
                      reset_text={reset_text}
                      window_label={row.window === "5h" ? "5H" : t("week")}
                      pool_group={row.pool_group === row.model_name ? undefined : row.pool_group}
                      reset_passed={row.reset_passed}
                      elapsed_tooltip={row.reset_passed ? t("elapsed_help") : undefined}
                    />
                  );
                })}
              </div>
              {current_rows.length > 0 ? (
                <div className="bento-gauges-footer">
                  <button
                    type="button"
                    className="bento-view-models-btn"
                    onClick={() => on_open_models(current_account.id)}
                  >
                    <span>{t("view_all_models", { count: String(modelNames(current_rows).length) })}</span>
                    <span aria-hidden="true">›</span>
                  </button>
                </div>
              ) : null}
            </>
          )}
        </article>
      ) : (
        <article className="bento-tile bento-active-tile bento-active-empty" aria-label={t("no_active_account")}>
          <div className="bento-active-empty-content">
            <h2 className="bento-active-empty-title">{t("no_active_account")}</h2>
            <p className="bento-active-empty-desc">{t("no_active_account_desc")}</p>
          </div>
        </article>
      )}

      <aside className="bento-tile bento-telemetry-tile">
        <div className="bento-telemetry-head">
          <span className="bento-telemetry-badge">LOCAL</span>
          <h3 className="bento-telemetry-title">{t("local_snapshots")}</h3>
        </div>
        <div className="bento-telemetry-metrics">
          <p className="muted">{t("snapshot_help")}</p>
          <div className="bento-metric-row">
            <span className="bento-metric-label">{t("available_accounts")}</span>
            <span className="bento-metric-value mono font-bold">{accounts_count}</span>
          </div>
        </div>

        <button
          type="button"
          className="bento-telemetry-add-btn"
          disabled={controls_locked}
          aria-busy={busy}
          title={t("refresh_session_hint")}
          onClick={on_refresh}
        >
          <ActionIcon icon_name="refresh" />
          <span>{busy ? t("refreshing") : t("read_cli")}</span>
        </button>
      </aside>
    </section>
  );
}
