import { expect, test } from "vitest";
import { localizeHostMessage, readLocale, themeDescriptionKey, translate } from "./locale";

test("a missing language stays Vietnamese", () => {
  expect(readLocale(null)).toBe("vi");
  expect(readLocale("fr")).toBe("vi");
  expect(readLocale("en")).toBe("en");
});

test("english replaces placeholders and known host messages", () => {
  expect(translate("en", "delete_title", { email: "ada@example.com" })).toBe("Delete ada@example.com?");
  expect(translate("vi", "dashboard_title")).toBe("Bảng điều khiển tài khoản");
  expect(translate("en", "dashboard_title")).toBe("Account Dashboard");
  expect(translate("vi", "settings_general")).toBe("Chung & Hạn mức");
  expect(translate("en", "settings_general")).toBe("General & Quota");
  expect(translate("vi", "settings_appearance")).toBe("Giao diện & Theme");
  expect(translate("en", "settings_appearance")).toBe("Appearance & Theme");
  expect(translate("vi", "settings_about")).toBe("Cập nhật & App");
  expect(translate("en", "settings_about")).toBe("Updates & App");
  expect(translate("vi", "quota_window_default")).toBe("Khung giờ hạn mức mặc định");
  expect(translate("en", "quota_window_default")).toBe("Default quota window");
  expect(translate("vi", "recommended")).toBe("Khuyên dùng");
  expect(translate("en", "recommended")).toBe("Recommended");
  expect(translate("vi", "view_all_models", { count: "5" })).toBe("Xem tất cả (5)");
  expect(translate("en", "view_all_models", { count: "5" })).toBe("View all (5)");
  expect(translate("vi", "supported_models_title")).toBe("Model hỗ trợ");
  expect(translate("en", "supported_models_title")).toBe("Supported Models");
  expect(translate("vi", "no_active_account")).toBe("Chưa có bản ghi hạn mức");
  expect(translate("en", "no_active_account")).toBe("No saved usage yet");
  expect(translate("vi", "protected_badge")).toBe("Được bảo vệ");
  expect(translate("vi", "resets_in_short", { time: "2h 46m" })).toBe("Reset sau 2h 46m");
  expect(translate("en", "resets_in_short", { time: "5d 19h" })).toBe("Resets in 5d 19h");
  expect(translate("vi", "elapsed_reset")).toBe("Đã qua giờ reset");
  expect(translate("en", "elapsed_reset")).toBe("Reset time passed");
  expect(translate("en", "assign_cli")).toContain("email");
  expect(translate("vi", "read_cli")).toBe("Làm mới từ CLI");
  expect(translate("vi", "auto_refresh_cli")).toBeTruthy();
  expect(translate("en", "auto_refresh_cli")).toBeTruthy();
  expect(translate("vi", "auto_refresh_cli_desc")).toBeTruthy();
  expect(translate("en", "auto_refresh_cli_desc")).toBeTruthy();
  expect(translate("vi", "auto_refresh_off")).toBe("Tắt");
  expect(translate("en", "auto_refresh_off")).toBe("Off");
  expect(translate("vi", "auto_refresh_minutes", { minutes: "30" })).toBe("30p");
  expect(translate("en", "auto_refresh_minutes", { minutes: "30" })).toBe("30m");
  expect(translate("vi", "tray_cooldown")).toBeTruthy();
  expect(translate("en", "tray_cooldown")).toBeTruthy();
  expect(translate("vi", "tray_cooldown_desc")).toBeTruthy();
  expect(translate("en", "tray_cooldown_desc")).toBeTruthy();
  expect(translate("vi", "non_affiliation_notice")).toContain("Google LLC");
  expect(translate("en", "non_affiliation_notice")).toContain("Google LLC");
  expect(localizeHostMessage("en", "snapshot_io")).toBe("Could not read or save local data.");
  expect(localizeHostMessage("en", "unexpected detail")).toBe("unexpected detail");
});

test("theme descriptions follow the preset id", () => {
  expect(themeDescriptionKey("nord")).toBe("theme_nord");
  expect(themeDescriptionKey("missing")).toBe("theme_violet");
});
