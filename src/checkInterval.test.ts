import { expect, test } from "vitest";
import { autoCheckIntervalOptions, normalizeAutoCheckInterval } from "./checkInterval";

test("check interval stays on a ten-minute step between 60 and 120", () => {
  expect(normalizeAutoCheckInterval(null)).toBe(60);
  expect(normalizeAutoCheckInterval(60)).toBe(60);
  expect(normalizeAutoCheckInterval(90)).toBe(90);
  expect(normalizeAutoCheckInterval(120)).toBe(120);
  expect(normalizeAutoCheckInterval(10)).toBe(60);
  expect(normalizeAutoCheckInterval(30)).toBe(60);
  expect(normalizeAutoCheckInterval(65)).toBe(60);
  expect(normalizeAutoCheckInterval(0)).toBe(60);
  expect(normalizeAutoCheckInterval(130)).toBe(60);
  expect(autoCheckIntervalOptions()).toEqual([60, 70, 80, 90, 100, 110, 120]);
});
