use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::AppState;
use crate::host::apply_quota_refresh;


pub struct ActiveRefreshGate {
    state: Mutex<bool>,
    cvar: Condvar,
}

impl ActiveRefreshGate {
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(false),
            cvar: Condvar::new(),
        }
    }

    pub fn try_acquire(&self) -> Option<ActiveRefreshGuard<'_>> {
        let mut in_flight = self.state.lock().ok()?;
        if *in_flight {
            return None;
        }
        *in_flight = true;
        Some(ActiveRefreshGuard { gate: self })
    }

    #[cfg(test)]
    pub fn is_in_flight(&self) -> bool {
        self.state.lock().map(|guard| *guard).unwrap_or(false)
    }

    pub fn wait_until_idle(&self, timeout: Duration) -> bool {
        let Ok(mut in_flight) = self.state.lock() else {
            return true;
        };
        let deadline = Instant::now() + timeout;
        while *in_flight {
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return false;
            };
            if remaining.is_zero() {
                return false;
            }
            let Ok((guard, wait_res)) = self.cvar.wait_timeout(in_flight, remaining) else {
                return false;
            };
            in_flight = guard;
            if wait_res.timed_out() && *in_flight {
                return false;
            }
        }
        true
    }
}

pub struct ActiveRefreshGuard<'a> {
    gate: &'a ActiveRefreshGate,
}

impl Drop for ActiveRefreshGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut in_flight) = self.gate.state.lock() {
            *in_flight = false;
            self.gate.cvar.notify_all();
        }
    }
}

static ACTIVE_REFRESH_GATE: ActiveRefreshGate = ActiveRefreshGate::new();
static LAST_OPEN_REFRESH_ATTEMPT: OnceLock<Mutex<Option<(String, Instant)>>> = OnceLock::new();
static LAST_IDE_RUNNING: OnceLock<Mutex<Option<bool>>> = OnceLock::new();

pub fn active_refresh_gate() -> &'static ActiveRefreshGate {
    &ACTIVE_REFRESH_GATE
}

fn last_open_refresh_attempt() -> &'static Mutex<Option<(String, Instant)>> {
    LAST_OPEN_REFRESH_ATTEMPT.get_or_init(|| Mutex::new(None))
}

pub fn attempt_within_cooldown(
    last_attempt: Option<(&str, Instant)>,
    account_id: &str,
    now: Instant,
    ttl: Duration,
) -> bool {
    let Some((last_id, ts)) = last_attempt else {
        return false;
    };
    last_id == account_id && now.saturating_duration_since(ts) < ttl
}

pub fn is_quota_stale(
    quota_refreshed_at: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
    ttl: Duration,
) -> bool {
    let Some(raw) = quota_refreshed_at.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) else {
        return true;
    };
    let elapsed = now.signed_duration_since(parsed.with_timezone(&chrono::Utc));
    let threshold = chrono::Duration::from_std(ttl).unwrap_or_else(|_| chrono::Duration::seconds(60));
    elapsed >= threshold
}

pub fn should_refresh_on_open(
    needs_relogin: bool,
    quota_refreshed_at: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
    ttl: Duration,
) -> bool {
    !needs_relogin && is_quota_stale(quota_refreshed_at, now, ttl)
}

#[derive(Clone, Default)]
pub struct SchedulerWakeup {
    inner: Arc<(Mutex<u64>, Condvar)>,
}

impl SchedulerWakeup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn notify(&self) {
        let (lock, cvar) = &*self.inner;
        if let Ok(mut generation) = lock.lock() {
            *generation = generation.wrapping_add(1);
            cvar.notify_all();
        }
    }

    pub fn wait_or_wake(&self, duration: Duration) -> bool {
        let (lock, cvar) = &*self.inner;
        let Ok(guard) = lock.lock() else {
            std::thread::sleep(duration);
            return false;
        };
        let start_gen = *guard;
        let result = cvar.wait_timeout_while(guard, duration, |gen| *gen == start_gen);
        match result {
            Ok((guard, _)) => *guard != start_gen,
            Err(_) => false,
        }
    }
}

pub fn start_hourly_quota_worker(app: AppHandle) {
    let app_ide_watcher = app.clone();
    // Giám sát nhẹ thay đổi tài khoản trong Antigravity IDE (mỗi 15 giây)
    std::thread::spawn(move || {
        let mut tick: u8 = 0;
        loop {
            std::thread::sleep(Duration::from_secs(15));
            check_ide_account_change(&app_ide_watcher);
            tick = tick.wrapping_add(1);
            if tick % 4 == 0 {
                crate::tray::refresh(&app_ide_watcher);
            }
        }
    });

    let wakeup = app.state::<AppState>().scheduler_wakeup.clone();
    std::thread::spawn(move || {
        // Kiểm tra hạn mức sau khi mở ứng dụng 2 giây, chỉ khi dữ liệu cũ hơn chu kỳ đã chọn
        if !wakeup.wait_or_wake(Duration::from_secs(2)) {
            let enabled = app
                .state::<AppState>()
                .store
                .lock()
                .map(|store| store.read_auto_check_quota())
                .unwrap_or(false);
            if should_run_background_quota_check(enabled, crate::host::any_antigravity_process_running()) {
                refresh_current_account_if_stale(&app, auto_check_wait(&app));
            }
        }

        loop {
            let woken_early = wakeup.wait_or_wake(auto_check_wait_with_jitter(&app));
            if woken_early {
                continue;
            }
            check_and_refresh_current_account(&app);
        }
    });
}

const AUTO_CHECK_JITTER_SECS: u64 = 5 * 60;

pub fn apply_auto_check_jitter(base: Duration, random_u64: u64) -> Duration {
    let span = AUTO_CHECK_JITTER_SECS.saturating_mul(2).saturating_add(1);
    let offset = (random_u64 % span) as i64 - AUTO_CHECK_JITTER_SECS as i64;
    if offset >= 0 {
        base.saturating_add(Duration::from_secs(offset as u64))
    } else {
        base.saturating_sub(Duration::from_secs((-offset) as u64))
            .max(Duration::from_secs(60))
    }
}

fn auto_check_wait_with_jitter(app: &AppHandle) -> Duration {
    let seed = uuid::Uuid::new_v4().as_u128() as u64;
    apply_auto_check_jitter(auto_check_wait(app), seed)
}

fn auto_check_wait(app: &AppHandle) -> Duration {
    let state = app.state::<AppState>();
    let minutes = match state.store.lock() {
        Ok(store) => store.read_auto_check_interval_minutes(),
        Err(_) => 60,
    };
    Duration::from_secs(minutes.saturating_mul(60))
}

pub fn check_ide_account_change(app: &AppHandle) {
    let state = app.state::<AppState>();
    let previous_current_id = {
        let Ok(store) = state.store.lock() else {
            return;
        };
        store.current_account_id().unwrap_or(None)
    };
    let has_live_token = crate::host::align_store_with_live_session(&state.store).unwrap_or(false);
    let (changed, pending_refresh, notification_msg) = {
        let Ok(mut store) = state.store.lock() else {
            return;
        };
        let current_id = store.current_account_id().unwrap_or(None);

        let pending = if state.switch_in_progress.load(std::sync::atomic::Ordering::Acquire) {
            None
        } else {
            store.take_pending_ide_refresh()
        };
        if previous_current_id != current_id {
            let msg = if let Some(ref new_id) = current_id {
                let email = store.read_record(new_id).map(|r| r.email).unwrap_or_default();
                if !email.is_empty() {
                    Some(format!(
                        "Tài khoản trên {} đã chuyển sang {email}",
                        crate::host::active_product_name()
                    ))
                } else {
                    None
                }
            } else if !has_live_token && previous_current_id.is_some() {
                Some(format!(
                    "{} đã đăng xuất tài khoản.",
                    crate::host::active_product_name()
                ))
            } else {
                None
            };
            (true, pending, msg)
        } else {
            (false, pending, None)
        }
    };

    let ide_running = crate::host::any_antigravity_process_running();
    let ide_changed = LAST_IDE_RUNNING
        .get_or_init(|| Mutex::new(None))
        .lock()
        .ok()
        .map(|mut guard| {
            let prev = *guard;
            *guard = Some(ide_running);
            prev.is_some_and(|was_running| was_running != ide_running)
        })
        .unwrap_or(false);

    if changed {
        crate::tray::refresh(app);
        let _ = app.emit("accounts-changed", ());
        if let Some(msg) = notification_msg {
            crate::notify::send_notification("Antigravity Switcher", &msg);
        }
    } else if ide_changed {
        let _ = app.emit("accounts-changed", ());
    }
    if let Some(account_id) = pending_refresh {
        spawn_switched_account_refresh(app, account_id);
    }
}

pub fn should_run_background_quota_check(auto_check_enabled: bool, ide_running: bool) -> bool {
    auto_check_enabled && ide_running
}

pub fn check_and_refresh_current_account(app: &AppHandle) {
    let state = app.state::<AppState>();
    let enabled = {
        let Ok(store) = state.store.lock() else {
            return;
        };
        store.read_auto_check_quota()
    };

    if !should_run_background_quota_check(enabled, crate::host::any_antigravity_process_running()) {
        return;
    }

    refresh_current_account_now(app);
}

fn run_active_account_refresh(app: &AppHandle, ttl: Option<Duration>) {
    let Some(_guard) = active_refresh_gate().try_acquire() else {
        return;
    };

    let state = app.state::<AppState>();
    let _ = crate::host::align_store_with_live_session(&state.store);
    let target_account_id = {
        let Ok(mut store) = state.store.lock() else {
            return;
        };
        if state.switch_in_progress.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let Some(account_id) = store.current_account_id().unwrap_or(None) else {
            return;
        };
        let switched = store.take_pending_ide_refresh().is_some();
        if let Some(ttl) = ttl.filter(|_| !switched) {
            let Ok(record) = store.read_record(&account_id) else {
                return;
            };
            if !should_refresh_on_open(
                record.needs_relogin,
                record.quota_refreshed_at.as_deref(),
                chrono::Utc::now(),
                ttl,
            ) {
                return;
            }
            let now_inst = Instant::now();
            if let Ok(mut guard) = last_open_refresh_attempt().lock() {
                let last_ref = guard.as_ref().map(|(id, ts)| (id.as_str(), *ts));
                if attempt_within_cooldown(last_ref, &account_id, now_inst, ttl) {
                    return;
                }
                *guard = Some((account_id.clone(), now_inst));
            }
        }
        account_id
    };

    let _ = app.emit("refreshing-account", Some(&target_account_id));

    let refresh_result = apply_quota_refresh(&state.store, &target_account_id);

    let _ = app.emit("refreshing-account", None::<String>);

    if refresh_result.is_ok() {
        crate::tray::refresh(app);
        let _ = app.emit("accounts-changed", ());
    }
}

pub fn run_post_switch_refresh_with<FCurrent, FRefresh>(
    gate: &ActiveRefreshGate,
    recheck_interval: Duration,
    mut is_still_current: FCurrent,
    refresh_fn: FRefresh,
) -> bool
where
    FCurrent: FnMut() -> bool,
    FRefresh: FnOnce(),
{
    loop {
        if !is_still_current() {
            return false;
        }
        if let Some(_guard) = gate.try_acquire() {
            if !is_still_current() {
                return false;
            }
            refresh_fn();
            return true;
        }
        // A slow refresh can span several HTTP timeouts. Recheck the target
        // periodically instead of dropping the only request for the new account.
        if gate.state.is_poisoned() || recheck_interval.is_zero() {
            return false;
        }
        gate.wait_until_idle(recheck_interval);
    }
}

pub fn refresh_switched_account(app: &AppHandle, account_id: &str) {
    let state = app.state::<AppState>();
    let is_still_current = || {
        let Ok(store) = state.store.lock() else {
            return false;
        };
        store.current_account_id().ok().flatten().as_deref() == Some(account_id)
    };
    run_post_switch_refresh_with(
        active_refresh_gate(),
        Duration::from_secs(1),
        is_still_current,
        || {
            let _ = app.emit("refreshing-account", Some(account_id));
            let refresh_result = apply_quota_refresh(&state.store, account_id);
            let _ = app.emit("refreshing-account", None::<String>);
            if refresh_result.is_ok() {
                crate::tray::refresh(app);
                let _ = app.emit("accounts-changed", ());
            }
        },
    );
}

pub fn spawn_switched_account_refresh(app: &AppHandle, account_id: String) {
    let app_handle = app.clone();
    std::thread::spawn(move || {
        refresh_switched_account(&app_handle, &account_id);
    });
}

pub fn refresh_current_account_now(app: &AppHandle) {
    run_active_account_refresh(app, None);
}

pub fn refresh_current_account_if_stale(app: &AppHandle, ttl: Duration) {
    run_active_account_refresh(app, Some(ttl));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::switcher::SwitchGuard;
    use std::time::Instant;

    #[test]
    fn scheduler_wakeup_interrupts_long_wait_immediately() {
        let wakeup = SchedulerWakeup::new();
        let notifier = wakeup.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            notifier.notify();
        });
        let started = Instant::now();
        let woken = wakeup.wait_or_wake(Duration::from_secs(60));
        assert!(woken);
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn scheduler_wakeup_times_out_when_not_notified() {
        let wakeup = SchedulerWakeup::new();
        assert!(!wakeup.wait_or_wake(Duration::from_millis(20)));
    }

    #[test]
    fn background_quota_check_requires_both_setting_and_running_ide() {
        assert!(should_run_background_quota_check(true, true));
        assert!(!should_run_background_quota_check(true, false));
        assert!(!should_run_background_quota_check(false, true));
        assert!(!should_run_background_quota_check(false, false));
    }

    #[test]
    fn quota_staleness_respects_ttl_and_skips_relogin_accounts() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-04T04:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let ttl = Duration::from_secs(60);

        assert!(should_refresh_on_open(false, None, now, ttl));
        assert!(should_refresh_on_open(false, Some("  "), now, ttl));
        assert!(should_refresh_on_open(false, Some("not-a-timestamp"), now, ttl));

        assert!(!should_refresh_on_open(
            false,
            Some("2026-12-04T03:59:01Z"),
            now,
            ttl,
        ));
        assert!(should_refresh_on_open(
            false,
            Some("2026-12-04T03:59:00Z"),
            now,
            ttl,
        ));
        // Future clock skew treated as fresh
        assert!(!should_refresh_on_open(
            false,
            Some("2026-12-04T04:05:00Z"),
            now,
            ttl,
        ));
        // Needs relogin skipped even if stale
        assert!(!should_refresh_on_open(true, None, now, ttl));
        assert!(!should_refresh_on_open(
            true,
            Some("2026-12-04T03:00:00Z"),
            now,
            ttl,
        ));
    }

    #[test]
    fn in_flight_guard_blocks_concurrent_acquisition_and_releases_on_drop() {
        let flag = std::sync::atomic::AtomicBool::new(false);
        {
            let guard = SwitchGuard::acquire(&flag);
            assert!(guard.is_some());
            assert!(SwitchGuard::acquire(&flag).is_none());
        }
        assert!(SwitchGuard::acquire(&flag).is_some());
    }

    #[test]
    fn open_refresh_attempt_cooldown_throttles_same_account_failures() {
        let ttl = Duration::from_secs(60);
        let t0 = Instant::now();
        assert!(!attempt_within_cooldown(None, "acc-1", t0, ttl));
        assert!(attempt_within_cooldown(
            Some(("acc-1", t0)),
            "acc-1",
            t0 + Duration::from_secs(30),
            ttl
        ));
        assert!(!attempt_within_cooldown(
            Some(("acc-1", t0)),
            "acc-2",
            t0 + Duration::from_secs(30),
            ttl
        ));
        assert!(!attempt_within_cooldown(
            Some(("acc-1", t0)),
            "acc-1",
            t0 + Duration::from_secs(60),
            ttl
        ));
    }

    #[test]
    fn active_refresh_gate_deduplicates_and_wakes_waiters_on_drop() {
        let gate = Arc::new(ActiveRefreshGate::new());
        let guard = gate.try_acquire().expect("first acquire succeeds");
        assert!(gate.is_in_flight());
        assert!(gate.try_acquire().is_none());

        let gate_waiter = Arc::clone(&gate);
        let handle = std::thread::spawn(move || gate_waiter.wait_until_idle(Duration::from_secs(2)));

        std::thread::sleep(Duration::from_millis(25));
        drop(guard);

        assert!(handle.join().unwrap());
        assert!(!gate.is_in_flight());
        assert!(gate.try_acquire().is_some());
    }

    #[test]
    fn auto_check_jitter_stays_within_five_minutes_of_base() {
        let base = Duration::from_secs(3600);
        let min_expected = Duration::from_secs(3300);
        let max_expected = Duration::from_secs(3900);

        let samples: Vec<Duration> = [0_u64, 1, 150, 300, 450, 600, u64::MAX]
            .into_iter()
            .map(|seed| apply_auto_check_jitter(base, seed))
            .collect();

        for sample in &samples {
            assert!(
                *sample >= min_expected && *sample <= max_expected,
                "jittered duration {sample:?} out of bounds [{min_expected:?}, {max_expected:?}]"
            );
        }
        assert_eq!(apply_auto_check_jitter(base, 0), min_expected);
        assert_eq!(apply_auto_check_jitter(base, 300), base);
        assert_eq!(apply_auto_check_jitter(base, 600), max_expected);

        // Clamps safely for short base durations without underflow
        let short = apply_auto_check_jitter(Duration::from_secs(60), 0);
        assert!(short >= Duration::from_secs(60));
    }

    #[test]
    fn post_switch_refresh_runs_immediately_when_gate_is_free_and_still_current() {
        let gate = ActiveRefreshGate::new();
        let called = std::sync::atomic::AtomicUsize::new(0);
        let ran = run_post_switch_refresh_with(
            &gate,
            Duration::from_secs(1),
            || true,
            || {
                called.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            },
        );
        assert!(ran);
        assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn post_switch_refresh_waits_for_in_flight_refresh_then_runs() {
        let gate = Arc::new(ActiveRefreshGate::new());
        let guard = gate.try_acquire().expect("initial guard acquired");
        let called = Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let gate_worker = Arc::clone(&gate);
        let called_worker = Arc::clone(&called);
        let handle = std::thread::spawn(move || {
            run_post_switch_refresh_with(
                &gate_worker,
                Duration::from_secs(2),
                || true,
                || {
                    called_worker.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                },
            )
        });

        std::thread::sleep(Duration::from_millis(25));
        assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 0);
        drop(guard);

        assert!(handle.join().unwrap());
        assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn post_switch_refresh_skips_when_account_no_longer_current() {
        let gate = Arc::new(ActiveRefreshGate::new());
        let guard = gate.try_acquire().expect("initial guard acquired");
        let still_current = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let called = Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let gate_worker = Arc::clone(&gate);
        let current_worker = Arc::clone(&still_current);
        let called_worker = Arc::clone(&called);
        let handle = std::thread::spawn(move || {
            run_post_switch_refresh_with(
                &gate_worker,
                Duration::from_secs(2),
                || current_worker.load(std::sync::atomic::Ordering::SeqCst),
                || {
                    called_worker.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                },
            )
        });

        std::thread::sleep(Duration::from_millis(25));
        still_current.store(false, std::sync::atomic::Ordering::SeqCst);
        drop(guard);

        assert!(!handle.join().unwrap());
        assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[test]
    fn post_switch_refresh_rechecks_current_after_wait_interval() {
        let gate = ActiveRefreshGate::new();
        let mut guard = gate.try_acquire();
        let mut checks = 0;
        let ran = run_post_switch_refresh_with(
            &gate,
            Duration::from_millis(5),
            || {
                checks += 1;
                if checks == 2 {
                    drop(guard.take());
                }
                true
            },
            || {},
        );
        assert!(ran);
    }
}
