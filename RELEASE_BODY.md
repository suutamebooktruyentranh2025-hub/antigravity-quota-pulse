# Antigravity Switcher v0.1.20

Phiên bản **v0.1.20** chuyển sang **đọc OAuth client tự động từ Antigravity IDE lúc chạy (runtime)** để bản build sạch 100% không nhúng credential, tăng cường bảo vệ chống quét hạn mức với **Jitter ±5 phút** + **mặc định chỉ kiểm tra thủ công**, đồng thời làm nổi bật UI tài khoản đang dùng và bổ sung tài liệu tiếng Anh (`README.en.md`).

---

## Điểm mới nổi bật (v0.1.20)

* **Tự động đọc OAuth client lúc chạy (Runtime IDE Discovery):**
  * Backend Rust tự đọc `main.js` (`oauthClient.js`) của Antigravity IDE ngay trên máy người dùng (kèm cache theo `modified_time`), nên bản DMG/EXE phát hành ra hoàn toàn sạch, không nhúng credential và tự động cập nhật khi Antigravity IDE đổi OAuth client.
  * Vẫn hỗ trợ fallback qua biến môi trường `ANTIGRAVITY_OAUTH_CLIENT_ID` / `ANTIGRAVITY_OAUTH_CLIENT_SECRET`.
* **Giảm rủi ro Anti-Abuse:**
  * Thêm độ lệch ngẫu nhiên **Jitter ±5 phút** cho chu kỳ tự động kiểm tra nền (`60–120 phút`) để tránh nhịp gọi đều như bot.
  * Đổi mặc định cài đặt mới thành **Chỉ kiểm tra thủ công** (`auto_check_quota = false`; người dùng đã cấu hình trước đó vẫn giữ nguyên).
* **Nâng cấp UI tài khoản Hiện tại & Dự phòng:**
  * Tài khoản **Hiện tại** nổi bật với thanh gradient dọc `4px` cạnh trái, phần đầu phủ tint nhẹ và chấm trạng thái phát sáng.
  * Các thẻ **Dự phòng** dịu xuống (`opacity: 0.72`, tự sáng rõ `100%` khi rê chuột/focus).
* **Tài liệu song ngữ & Windows:** Bổ sung `README.en.md` tiếng Anh và cập nhật đường dẫn lưu trữ + phím tắt `Ctrl+F` cho Windows trong `README.md`.

---

## 📦 Tải về bản cài đặt (Download Installers)

* **macOS (Apple Silicon M1/M2/M3/M4):** `Antigravity Switcher_0.1.20_aarch64.dmg`
* **Windows (64-bit):** `Antigravity Switcher_0.1.20_x64-setup.exe`
