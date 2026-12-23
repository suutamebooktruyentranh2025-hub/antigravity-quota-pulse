import {
  formatResetCountdown,
  isAccountCritical,
  primaryRowsForWindow,
  quotaTone,
  rowsForWindow,
  modelNames,
  type AccountRecord,
  type QuotaWindow,
} from "../filterAccounts";
import { formatDisplayEmail } from "../formatEmail";
import { translate, type Locale, type MessageKey } from "../locale";
import { ActionIcon } from "./ActionIcon";
import { QuotaFetchedLabel } from "./QuotaFetchedLabel";

interface AccountCardProps {
  account: AccountRecord;
  is_current: boolean;
  controls_locked: boolean;
  quota_window: QuotaWindow;
  now_ms: number;
  locale: Locale;
  on_edit_meta: (account: AccountRecord) => void;
  on_delete: (account: AccountRecord) => void;
  on_open_models: (account_id: string) => void;
}

export function AccountGridCard({
  account,
  is_current,
  controls_locked,
  quota_window,
  now_ms,
  locale,
  on_edit_meta,
  on_delete,
  on_open_models,
}: AccountCardProps) {
  const t = (key: MessageKey, values?: Record<string, string>) => translate(locale, key, values);
  const all_rows = rowsForWindow(account, quota_window, now_ms);
  const quota_rows = primaryRowsForWindow(account, quota_window, 4, now_ms);
  const grouped = all_rows.some((row) => row.models?.length);
  const count = modelNames(all_rows).length;
  const extra_model_count = grouped ? count : all_rows.length - quota_rows.length;
  const is_critical = is_current && isAccountCritical(account, now_ms);

  return (
    <article className={is_current ? "bento-card current" : "bento-card"}>
      <div className="bento-card-top">
        <div className="bento-card-identity">
          <span className={is_current ? "account-status-dot active" : "account-status-dot"} aria-hidden="true" />
          <div className="bento-card-meta">
            <div className="bento-card-email" title={account.email}>{formatDisplayEmail(account.email)}</div>
            <div className="badge-row">
              {account.tier ? (
                <span className={`tier-badge ${account.tier.toLowerCase()}`}>
                  {account.tier === "FREE" ? "FREE" : account.tier}
                </span>
              ) : null}
              {account.label ? <span className="account-label-badge">{account.label}</span> : null}
              {account.protected ? (
                <span className="protected-badge" title={t("protected_account")}>🛡️</span>
              ) : null}
              {<span className="reserve-badge">{t(is_current ? "latest_snapshot" : "offline")}</span>}
            </div>
            <QuotaFetchedLabel iso={account.quota_refreshed_at} now_ms={now_ms} locale={locale} />
          </div>
        </div>
        <div className="bento-card-header-actions">
          <button
            className="icon-button"
            disabled={controls_locked}
            aria-label={t("edit_account_meta")}
            title={t("edit_account_meta")}
            onClick={() => on_edit_meta(account)}
          >
            <ActionIcon icon_name="tag" />
          </button>
          <button
            className="icon-button danger"
            disabled={controls_locked || account.protected}
            aria-label={t("delete")}
            title={t("delete")}
            onClick={() => on_delete(account)}
          >
            <ActionIcon icon_name="trash" />
          </button>
        </div>
      </div>
      {is_critical ? (
        <div className="critical-quota-banner" role="alert">
          <span className="critical-quota-icon">🚨</span>
          <span>{t("quota_critical_warning")}</span>
        </div>
      ) : null}
      {quota_rows.length === 0 ? (
        <p className="muted">{t("no_quota")}</p>
      ) : (
        <div className="bento-mini-quotas">
          {quota_rows.map((row) => {
            const tone = quotaTone(row.percent_remaining);
            const countdown = formatResetCountdown(row.reset_at, now_ms);
            return (
              <div className={`bento-mini-bar ${tone}`} key={`${row.model_name}-${row.window}-${row.reset_at}`}>
                <div className="bento-mini-bar-labels">
                  <span
                    className="bento-mini-name"
                    title={row.pool_group ? `${row.model_name} • ${row.pool_group}` : row.model_name}
                  >
                    {row.model_name}
                  </span>
                  <span className="bento-mini-pct mono">
                    {row.percent_remaining}%
                  </span>
                </div>
                <div className="bento-mini-track">
                  <div
                    className="bento-mini-fill"
                    style={{ width: `${Math.max(0, Math.min(100, row.percent_remaining))}%` }}
                  />
                </div>
                {row.reset_passed ? (
                  <div className="bento-mini-reset-line bento-mini-estimated mono" title={t("elapsed_help")}>
                    {t("elapsed_reset")}
                  </div>
                ) : countdown ? (
                  <div className="bento-mini-reset-line mono" title={t("resets_in", { time: countdown })}>
                    {t("resets_in_short", { time: countdown })}
                  </div>
                ) : null}
              </div>
            );
          })}
          {extra_model_count > 0 ? (
            <button
              type="button"
              className="bento-more-models-btn"
              onClick={() => on_open_models(account.id)}
            >
              {t(grouped ? "view_all_models" : "more_models", { count: String(extra_model_count) })}
            </button>
          ) : null}
        </div>
      )}
    </article>
  );
}

export function AccountListRow({
  account,
  is_current,
  controls_locked,
  quota_window,
  now_ms,
  locale,
  on_edit_meta,
  on_delete,
  on_open_models,
}: AccountCardProps) {
  const t = (key: MessageKey, values?: Record<string, string>) => translate(locale, key, values);
  const all_rows = rowsForWindow(account, quota_window, now_ms);
  const quota_rows = primaryRowsForWindow(account, quota_window, 4, now_ms);
  const grouped = all_rows.some((row) => row.models?.length);
  const count = modelNames(all_rows).length;
  const extra_model_count = grouped ? count : all_rows.length - quota_rows.length;
  const is_critical = is_current && isAccountCritical(account, now_ms);
  const has_warning = is_critical;

  return (
    <article className={is_current ? "account-row current" : "account-row"}>
      <div className="account-row-identity">
        <span className={is_current ? "account-status-dot active" : "account-status-dot"} aria-hidden="true" />
        <div className="account-row-details">
          <div className="account-row-email" title={account.email}>{formatDisplayEmail(account.email)}</div>
          <div className="account-row-badges">
            {account.tier ? (
              <span className={`tier-badge ${account.tier.toLowerCase()}`}>
                {account.tier === "FREE" ? "FREE" : account.tier}
              </span>
            ) : null}
            {account.label ? <span className="account-label-badge">{account.label}</span> : null}
            {account.protected ? (
              <span className="protected-badge" title={t("protected_account")}>🛡️</span>
            ) : null}
            {has_warning ? <span className="warn-badge" title={t("needs_attention")}>⚠️</span> : null}
          </div>
          <QuotaFetchedLabel iso={account.quota_refreshed_at} now_ms={now_ms} locale={locale} />
        </div>
      </div>

      <div className="account-row-quotas">
        {quota_rows.length === 0 ? (
          <span className="muted text-xs">{t("no_quota")}</span>
        ) : (
          <>
            {quota_rows.map((row) => {
              const tone = quotaTone(row.percent_remaining);
              const countdown = formatResetCountdown(row.reset_at, now_ms);
              const reset_suffix = row.reset_passed
                ? ` • ${t("elapsed_help")}`
                : countdown
                  ? ` • ${t("resets_in", { time: countdown })}`
                  : "";
              return (
                <div
                  key={`${row.model_name}-${row.window}`}
                  className={`compact-quota-chip ${tone}`}
                  title={
                    row.pool_group
                      ? `${row.model_name} (${row.pool_group}): ${row.percent_remaining}%${reset_suffix}`
                      : `${row.model_name}: ${row.percent_remaining}%${reset_suffix}`
                  }
                >
                  <span className="compact-quota-name">{row.model_name}</span>
                  <span className="compact-quota-pct mono">
                    {row.percent_remaining}%
                  </span>
                  {row.reset_passed ? (
                    <span className="compact-quota-reset mono">· {t("elapsed_reset")}</span>
                  ) : countdown ? (
                    <span className="compact-quota-reset mono">· {countdown}</span>
                  ) : null}
                </div>
              );
            })}
            {extra_model_count > 0 ? (
              <button
                type="button"
                className="compact-more-models-btn"
                title={t("view_all_models", { count: String(count) })}
                onClick={() => on_open_models(account.id)}
              >
                {grouped ? t("view_all_models", { count: String(count) }) : `+${extra_model_count}`}
              </button>
            ) : null}
          </>
        )}
      </div>

      <div className="account-row-actions">
        <button
          className="icon-button"
          disabled={controls_locked}
          aria-label={t("edit_account_meta")}
          title={t("edit_account_meta")}
          onClick={() => on_edit_meta(account)}
        >
          <ActionIcon icon_name="tag" />
        </button>
        <button
          className="icon-button danger"
          disabled={controls_locked || account.protected}
          aria-label={t("delete")}
          title={t("delete")}
          onClick={() => on_delete(account)}
        >
          <ActionIcon icon_name="trash" />
        </button>
      </div>
    </article>
  );
}
