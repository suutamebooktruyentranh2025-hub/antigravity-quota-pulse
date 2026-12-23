# Antigravity Switcher v1.1.0

Phiên bản **v1.1.0** tự động kiểm tra hạn mức ngay sau khi chuyển tài khoản, bảo toàn các lượt làm mới hạn mức đang chờ xử lý khi có thao tác chuyển tài khoản song song, và làm mới biểu tượng chữ A chuẩn Antigravity trên icon ứng dụng lẫn tài liệu.

---

## Điểm mới nổi bật (v1.1.0)

* **Tự động kiểm tra hạn mức sau khi đổi tài khoản:**
  * Ngay khi chuyển tài khoản thành công (từ giao diện chính, menu bar tray hoặc phát hiện đổi từ bên ngoài trong Antigravity IDE), backend tự động làm mới hạn mức ở background mà không làm chậm quá trình mở lại IDE.
  * Tái sử dụng `access_token` vừa làm mới trong cache để tránh thừa một lượt gọi OAuth.
* **Bảo toàn lượt làm mới & loại bỏ kết quả phiên cũ:**
  * Giữ lại các lượt làm mới hạn mức đang chờ và bỏ qua kết quả từ phiên cũ khi người dùng đã chuyển sang tài khoản khác.
* **Icon Antigravity mới & tài liệu song ngữ:**
  * Phối màu lại biểu tượng chữ A cho toàn bộ icon app/tray trên macOS & Windows và hiển thị trong `README.md` / `README.en.md`.

---

## 📦 Tải về bản cài đặt (Download Installers)

* **macOS (Apple Silicon M1/M2/M3/M4):** `Antigravity Switcher_1.1.0_aarch64.dmg`
* **Windows (64-bit):** `Antigravity Switcher_1.1.0_x64-setup.exe`
