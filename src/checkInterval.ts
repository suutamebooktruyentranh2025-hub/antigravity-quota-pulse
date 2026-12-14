const DEFAULT_CHECK_INTERVAL_MINUTES = 60;
const MIN_CHECK_INTERVAL_MINUTES = 60;
const MAX_CHECK_INTERVAL_MINUTES = 120;

export function normalizeAutoCheckInterval(minutes: number | null): number {
  if (
    minutes !== null &&
    Number.isInteger(minutes) &&
    minutes >= MIN_CHECK_INTERVAL_MINUTES &&
    minutes <= MAX_CHECK_INTERVAL_MINUTES &&
    minutes % 10 === 0
  ) {
    return minutes;
  }
  return DEFAULT_CHECK_INTERVAL_MINUTES;
}

export function autoCheckIntervalOptions(): number[] {
  const interval_options: number[] = [];
  for (let minutes = MIN_CHECK_INTERVAL_MINUTES; minutes <= MAX_CHECK_INTERVAL_MINUTES; minutes += 10) {
    interval_options.push(minutes);
  }
  return interval_options;
}
