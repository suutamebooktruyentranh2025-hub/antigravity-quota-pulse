# Antigravity Switcher v1.0.0

Phiên bản **v1.0.0** đánh dấu cột mốc ổn định đầu tiên: tự động đọc OAuth client từ **Antigravity IDE** lúc chạy để bản build sạch 100% không nhúng credential, bổ sung lớp bảo vệ anti-abuse (**Jitter ±5 phút** & mặc định **chỉ kiểm tra thủ công**), nâng cấp giao diện **Dark Mode chuẩn Antigravity IDE** cùng thẻ tài khoản đang dùng nổi bật, và hỗ trợ tài liệu song ngữ Anh/Việt.

---

## Điểm mới nổi bật (v1.0.0)

* **Tự động đọc OAuth client lúc chạy (Runtime IDE Discovery):**
  * Backend Rust tự đọc `main.js` (`oauthClient.js`) của Antigravity IDE ngay trên máy người dùng (kèm cache theo `modified_time`), nên bản DMG/EXE phát hành ra hoàn toàn sạch, không nhúng credential và tự động cập nhật khi Antigravity IDE đổi OAuth client.
  * Vẫn hỗ trợ fallback qua biến môi trường `ANTIGRAVITY_OAUTH_CLIENT_ID` / `ANTIGRAVITY_OAUTH_CLIENT_SECRET`.
* **Giảm rủi ro Anti-Abuse:**
  * Thêm độ lệch ngẫu nhiên **Jitter ±5 phút** cho chu kỳ tự động kiểm tra nền (`60–120 phút`) để tránh nhịp gọi đều như bot.
  * Đổi mặc định cài đặt mới thành **Chỉ kiểm tra thủ công** (`auto_check_quota = false`; người dùng đã cấu hình trước đó vẫn giữ nguyên).
* **Dark Mode chuẩn Antigravity IDE & UI tài khoản Hiện tại:**
  * Làm lại bảng màu Dark Mode theo tông xám than trung tính (`#141416` / `#1c1d21` / `#2e3038`), tăng độ tương phản chữ/viền và dịu mắt hơn cho banner cảnh báo.
  * Tài khoản **Hiện tại** nổi bật với thanh gradient dọc `4px` cạnh trái, phần đầu phủ tint nhẹ và chấm trạng thái phát sáng; các thẻ **Dự phòng** dịu xuống (`opacity: 0.72`, tự sáng rõ `100%` khi rê chuột/focus).
* **Tài liệu song ngữ, Windows & Release Notes tự động:** Bổ sung `README.en.md` tiếng Anh, cập nhật đường dẫn lưu trữ + phím tắt `Ctrl+F` cho Windows trong `README.md`, và tự động lấy release notes từ `release-notes/<tag>.md` trong CI.

---

## 📦 Tải về bản cài đặt (Download Installers)

* **macOS (Apple Silicon M1/M2/M3/M4):** `Antigravity Switcher_1.0.0_aarch64.dmg`
* **Windows (64-bit):** `Antigravity Switcher_1.0.0_x64-setup.exe`
