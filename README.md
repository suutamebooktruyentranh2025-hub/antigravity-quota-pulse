<p align="center">
  <img src="src/assets/logo.png" alt="QuotaPulse" width="100" height="100" />
</p>

<h1 align="center">QuotaPulse</h1>

<p align="center">
  <a href="README.md"><b>Tiếng Việt</b></a> • <a href="README.en.md"><b>English</b></a>
</p>

> **Lưu ý:** QuotaPulse là công cụ cộng đồng độc lập — **không liên kết, không được chứng thực hay tài trợ bởi Google LLC**.

Theo dõi hạn mức của nhiều tài khoản bằng bản ghi cục bộ trên máy. Ứng dụng đọc hạn mức của phiên **Antigravity CLI** đang đăng nhập qua lệnh chính thức `agy usage --json`, hiển thị `%` hạn mức còn lại ngay trên thanh menu (tray icon), và hỗ trợ tự động kiểm tra định kỳ theo chu kỳ bạn chọn. Nếu đọc lỗi, dữ liệu cũ được giữ nguyên.

![Dashboard với dữ liệu cũ đã ẩn danh](assets/dashboard.png)

## Cách sử dụng

1. Cài [Antigravity CLI 1.5.22 trở lên](https://antigravity.google/docs/cli/commands/usage/). Đăng nhập trực tiếp trong CLI. Phiên IDE có thể khác phiên CLI. Đăng nhập bằng Gemini API key không hỗ trợ lệnh này.
2. Bấm **Làm mới từ CLI** để cập nhật ngay. App chạy `agy usage --json` và tự lưu theo email. Khi thiếu email trong kết quả, app đối chiếu `agy login --status` trước và sau lần đọc. Nếu tài khoản thay đổi, app dừng lưu. Chỉ nhập thủ công khi không xác định được email. Gói dịch vụ được giữ nguyên nếu CLI không cung cấp. Bấm **Xem tất cả** để xem các model dùng chung hạn mức.
3. Khi tự đăng nhập tài khoản khác trong CLI, lặp lại bước 2. Các tài khoản còn lại chỉ hiển thị số liệu đã lưu. App không chuyển hồ sơ, không đọc kho phiên IDE và không lưu token OAuth.
4. Trong **Cài đặt → Chung & Hạn mức**, bạn có thể tùy chỉnh:
   - **Tự động kiểm tra hạn mức CLI:** `Tắt / 5p / 10p / 15p / 30p / 60p` (mặc định `30p`).
   - **Chờ làm mới khi mở từ khay:** `5p / 10p / 15p` (mặc định `5p`).
5. Chọn **5H** hoặc **Tuần**. Đồng hồ chạy cục bộ. Sau mốc reset, tỷ lệ vẫn là giá trị đo lần cuối. Nếu CLI không trả giờ reset thì không có đếm ngược.
6. Có thể tìm kiếm, lọc, sắp xếp, đặt nhãn hoặc bảo vệ bản ghi khỏi xóa. Đóng cửa sổ để thu về khay hệ thống (hiển thị `%` quota trên macOS menu bar). Chọn **Thoát** để đóng hẳn.

## Dữ liệu cục bộ

Email, nhãn, trạng thái bảo vệ, thời điểm lấy và hạn mức nằm trong SQLite trên máy. Tệp này không được mã hóa riêng. Không chia sẻ tệp nếu chưa loại thông tin cá nhân.

- macOS · `~/Library/Application Support/QuotaPulse/snapshots.sqlite`
- Windows · `%APPDATA%/QuotaPulse/snapshots.sqlite`

Khi nâng cấp từ bản cũ (`Antigravity Switcher`), app tự động sao chép một lần `snapshots.sqlite` và `ui-locale` sang thư mục `QuotaPulse` nếu chưa tồn tại. Nếu trước đây bạn dùng bản `v1.x` có lưu token OAuth cũ trong macOS Keychain / Windows Credential Manager, bạn có thể chủ động xóa thủ công các mục cũ đó vì `v2.0.0` không còn sử dụng hay lưu token nữa.

## Cài từ file DMG (macOS)

File cài có dạng `QuotaPulse_2.0.0_aarch64.dmg` trên máy Apple Silicon, hoặc `QuotaPulse_2.0.0_x86_64.dmg` trên máy Intel.

1. Tải và mở file `.dmg`.
2. Kéo **QuotaPulse** vào thư mục **Applications**.
3. Tháo đĩa (eject), rồi mở app từ `/Applications`.
4. Lần đầu macOS có thể chặn app chưa công chứng (notarize). Bấm chuột phải vào app, chọn **Open**, rồi xác nhận **Open**.
5. Nếu vẫn bị chặn, vào **System Settings → Privacy & Security** và chọn **Open Anyway**.
6. Hoặc chạy lệnh sau trong Terminal nếu Gatekeeper chặn:

```bash
sudo xattr -rd com.apple.quarantine "/Applications/QuotaPulse.app"
```

> **Mẹo:** Khi đóng cửa sổ, app vẫn tiếp tục chạy ngầm trên thanh menu (Menu bar tray). Thoát hẳn app bằng cách bấm chuột phải vào icon tray và chọn **Thoát**.

---

## Cài từ file EXE (Windows)

File cài có dạng `QuotaPulse_2.0.0_x64-setup.exe`.

1. Chạy file `setup.exe`.
2. Nếu Windows SmartScreen hiện cảnh báo, chọn **More info** → **Run anyway**.
3. Làm theo trình cài đặt để hoàn tất. App sẽ xuất hiện trong Start Menu và Khay hệ thống (System Tray).

---

## Build từ mã nguồn

Cả hai hệ điều hành dùng chung các bước sau, trong thư mục dự án:

```bash
npm install
```

Tiến hành build gói ứng dụng:

```bash
npm run tauri build
```

Chạy chế độ phát triển (Development):

```bash
npm run tauri dev
```

---

## 📄 Giấy phép (License)

Phát hành theo giấy phép [MIT License](LICENSE). Phần mềm được cung cấp nguyên trạng (*"AS IS"*), không kèm bất kỳ bảo đảm nào; tác giả và người đóng góp không chịu trách nhiệm đối với mọi rủi ro hoặc thiệt hại phát sinh trong quá trình sử dụng.

QuotaPulse là dự án mã nguồn mở cộng đồng độc lập, **không liên kết, không được chứng thực hay tài trợ bởi Google LLC**.
