# QuotaPulse v2.0.0

Phiên bản **v2.0.0** chuyển hoàn toàn sang mô hình **snapshot cục bộ qua CLI chính thức (`agy usage --json`)**, đổi tên thành **QuotaPulse** với icon độc lập, hiển thị `%quota` trên tray icon, bổ sung cấu hình chu kỳ tự kiểm tra CLI & cooldown mở từ khay, và gia cố bảo mật updater/CSP.

> **Breaking Change:** Không còn chuyển phiên IDE, không đọc kho xác thực IDE và không lưu token OAuth. Dữ liệu `snapshots.sqlite` từ `Antigravity Switcher` được tự động di chuyển một lần sang `QuotaPulse`.

---

## Điểm mới nổi bật (v2.0.0)

* **Kiến trúc Snapshot-only qua Antigravity CLI:** Chỉ dùng `agy usage --json` và `agy login --status`, xóa hoàn toàn code OAuth/endpoint nội bộ cũ và `repo-context.xml`.
* **Thương hiệu & Icon độc lập:** Đổi tên thành **QuotaPulse** với icon vòng tròn hạn mức + sóng xung độc lập (`#6366f1` → `#8b5cf6` → `#06b6d4`), kèm Non-affiliation Disclaimer rõ ràng trong README và Cài đặt.
* **Tray `%quota` & Kiểm tra định kỳ tùy chỉnh:** Hiển thị `{pct}%` trên macOS menu bar; tùy chọn tự kiểm tra nền `Tắt / 5p / 10p / 15p / 30p / 60p` (mặc định `30p`) và cooldown mở từ khay `5p / 10p / 15p` (mặc định `5p`).
* **Bảo mật:** Kiểm tra URL/filename tải cập nhật trong `updater.rs`, bỏ nội suy shell khi relaunch macOS và bật CSP trong `tauri.conf.json`.

---

## 📦 Tải về bản cài đặt (Download Installers)

* **macOS (Apple Silicon M1/M2/M3/M4):** `QuotaPulse_2.0.0_aarch64.dmg`
* **Windows (64-bit):** `QuotaPulse_2.0.0_x64-setup.exe`
