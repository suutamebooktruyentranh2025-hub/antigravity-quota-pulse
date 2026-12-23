import { expect, it } from "vitest";
import { createRefreshGate, readAutoRefreshMinutes, readTrayCooldownMinutes } from "./refreshGate";

it("runs on startup once and throttles tray reopenings until five minutes after completion", () => {
  const gate = createRefreshGate();
  expect(gate.begin("startup", 0)).toBe(true);
  expect(gate.begin("manual", 1)).toBe(false);
  gate.finish(100);
  expect(gate.begin("startup", 101)).toBe(false);
  expect(gate.begin("tray", 300099)).toBe(false);
  expect(gate.begin("tray", 300100)).toBe(true);
});

it("allows immediate manual retry and resets the tray cooldown", () => {
  const gate = createRefreshGate();
  gate.begin("startup", 0);
  gate.finish(10);
  expect(gate.begin("manual", 200000)).toBe(true);
  expect(gate.begin("tray", 400000)).toBe(false);
  gate.finish(400001);
  expect(gate.begin("tray", 400002)).toBe(false);
});

it("reads valid auto refresh intervals and defaults invalid values to 30 minutes", () => {
  expect(readAutoRefreshMinutes(null)).toBe(30);
  expect(readAutoRefreshMinutes("invalid")).toBe(30);
  expect(readAutoRefreshMinutes("7")).toBe(30);
  expect(readAutoRefreshMinutes("0")).toBe(0);
  expect(readAutoRefreshMinutes("5")).toBe(5);
  expect(readAutoRefreshMinutes("10")).toBe(10);
  expect(readAutoRefreshMinutes("15")).toBe(15);
  expect(readAutoRefreshMinutes("30")).toBe(30);
  expect(readAutoRefreshMinutes("60")).toBe(60);
});

it("reads valid tray cooldown options and defaults invalid values to 5 minutes", () => {
  expect(readTrayCooldownMinutes(null)).toBe(5);
  expect(readTrayCooldownMinutes("invalid")).toBe(5);
  expect(readTrayCooldownMinutes("2")).toBe(5);
  expect(readTrayCooldownMinutes("5")).toBe(5);
  expect(readTrayCooldownMinutes("10")).toBe(10);
  expect(readTrayCooldownMinutes("15")).toBe(15);
});

it("respects custom tray cooldown durations", () => {
  const gate = createRefreshGate();
  const tenMin = 10 * 60_000;
  expect(gate.begin("startup", 0, 0, tenMin)).toBe(true);
  gate.finish(1_000);
  expect(gate.begin("tray", 1_000 + tenMin - 1, 0, tenMin)).toBe(false);
  expect(gate.begin("tray", 1_000 + tenMin, 0, tenMin)).toBe(true);
});

it("throttles periodic refreshes by interval and resets after manual or tray refresh", () => {
  const gate = createRefreshGate();
  const thirtyMin = 30 * 60_000;

  expect(gate.begin("periodic", 0, 0)).toBe(false);
  expect(gate.begin("periodic", 0)).toBe(false);
  expect(gate.begin("periodic", 0, thirtyMin)).toBe(false);

  expect(gate.begin("startup", 1_000, thirtyMin)).toBe(true);
  gate.finish(2_000);

  expect(gate.begin("periodic", 2_000 + thirtyMin - 1, thirtyMin)).toBe(false);
  expect(gate.begin("periodic", 2_000 + thirtyMin, thirtyMin)).toBe(true);
  gate.finish(2_000 + thirtyMin + 500);

  // Manual refresh resets the periodic countdown
  const manualAt = 2_000 + thirtyMin + 60_000;
  expect(gate.begin("manual", manualAt, thirtyMin)).toBe(true);
  gate.finish(manualAt + 100);
  expect(gate.begin("periodic", manualAt + 100 + thirtyMin - 1, thirtyMin)).toBe(false);
  expect(gate.begin("periodic", manualAt + 100 + thirtyMin, thirtyMin)).toBe(true);
});
