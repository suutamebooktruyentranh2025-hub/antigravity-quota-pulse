# Antigravity Switcher v0.1.19

Phiên bản **v0.1.19** giảm số lần gọi API hạn mức và **dự đoán hạn mức 5H offline** dựa trên mốc reset của lần fetch gần nhất.

---

## Điểm mới nổi bật (v0.1.19)

* **Không còn tự fetch khi quay lại app:** Mở lại cửa sổ hoặc bấm icon Tray (trái/phải) chỉ hiển thị cửa sổ/menu, không gửi request. Hạn mức vẫn được cập nhật qua tự động kiểm tra nền theo chu kỳ, lần kiểm tra ngay sau khi mở app và nút **Làm mới**.
* **Dự đoán hạn mức 5H không cần fetch:** Khi mốc reset của khung 5H đã qua, app hiển thị `~100%` kèm nhãn **Dự đoán / Est.** (khung Tuần không bị dự đoán). Áp dụng nhất quán ở:
  * Thanh menu và tooltip Tray (`5H ~100% (Dự đoán)`), nhãn từng tài khoản trong menu Tray và cảnh báo hạn mức thấp.
  * Đồng hồ tròn tài khoản hiện tại, thẻ lưới, danh sách, cửa sổ model, tài khoản dự phòng gợi ý chuyển nhanh và các kiểu sắp xếp.
* **Tray tự tính lại mỗi phút** (không gọi API), giữ đếm ngược và số dự đoán luôn khớp với thời gian thực.
* **Chu kỳ tự động kiểm tra tối thiểu 60 phút:** Cài đặt **Tự động kiểm tra hạn mức** chỉ còn các mức `60–120 phút` (mặc định `60 phút`; giá trị cũ dưới 60 tự chuyển về 60). Lần kiểm tra khi mở app chỉ chạy nếu dữ liệu đã cũ hơn chu kỳ đã chọn. Muốn số liệu mới hơn, bấm nút **Làm mới**.

> Số dự đoán giả định hạn mức hồi đầy đúng giờ reset đã lưu; bấm **Làm mới** để lấy số liệu thật bất cứ lúc nào.

---

## 📦 Tải về bản cài đặt (Download Installers)

* **macOS (Apple Silicon M1/M2/M3/M4):** `Antigravity Switcher_0.1.19_aarch64.dmg`
* **Windows (64-bit):** `Antigravity Switcher_0.1.19_x64-setup.exe`
