<p align="center">
  <img src="src/assets/logo.png" alt="Antigravity Switcher" width="100" height="100" />
</p>

<h1 align="center">Antigravity Switcher</h1>

<p align="center">
  <a href="README.md"><b>Tiếng Việt</b></a> • <a href="README.en.md"><b>English</b></a>
</p>

Theo dõi hạn mức của nhiều tài khoản bằng bản ghi trên máy. Ứng dụng đọc hạn mức của phiên **Antigravity CLI** đang đăng nhập một lần khi khởi động. Khi mở lại cửa sổ đã ẩn từ menu bar, app chỉ đọc lại nếu đã qua ít nhất 5 phút kể từ lần thử gần nhất. Không có vòng lặp truy vấn. Nếu đọc lỗi, dữ liệu cũ được giữ nguyên.

![Dashboard với dữ liệu cũ đã ẩn danh](assets/dashboard.png)

## Cách sử dụng

1. Cài [Antigravity CLI 1.5.22 trở lên](https://antigravity.google/docs/cli/commands/usage/). Đăng nhập trực tiếp trong CLI. Phiên IDE có thể khác phiên CLI. Đăng nhập bằng Gemini API key không hỗ trợ lệnh này.
2. Bấm **Làm mới từ CLI** để cập nhật ngay, kể cả trong 5 phút chờ. App chạy một lần `agy usage --json` và tự lưu theo email. Khi thiếu email trong kết quả, app đối chiếu `agy login --status` trước và sau lần đọc. Nếu tài khoản thay đổi, app dừng lưu. Chỉ nhập thủ công khi không xác định được email. Gói dịch vụ được giữ nguyên nếu CLI không cung cấp. Bấm **Xem tất cả** để xem các model dùng chung hạn mức.
3. Khi tự đăng nhập tài khoản khác trong CLI, lặp lại bước 2. Các tài khoản còn lại chỉ hiển thị số liệu đã lưu. App không chuyển hồ sơ, đọc kho phiên IDE hay lưu token OAuth.
4. Chọn **5H** hoặc **Tuần**. Đồng hồ chạy cục bộ. Sau mốc reset, tỷ lệ vẫn là giá trị đo lần cuối. Nếu CLI không trả giờ reset thì không có đếm ngược. CLI có thể trả hạn mức theo nhóm thay vì theo từng model như trong dữ liệu cũ.
5. Có thể tìm kiếm, lọc, sắp xếp, đặt nhãn hoặc bảo vệ bản ghi khỏi xóa. Đóng cửa sổ để thu về khay hệ thống. Chọn **Thoát** để đóng hẳn.

## Dữ liệu cục bộ

Email, nhãn, trạng thái bảo vệ, thời điểm lấy và hạn mức nằm trong SQLite trên máy. Tệp này không được mã hóa riêng. Không chia sẻ tệp nếu chưa loại thông tin cá nhân.

- macOS · `~/Library/Application Support/Antigravity Switcher/snapshots.sqlite`
- Windows · `%APPDATA%/Antigravity Switcher/snapshots.sqlite`

Khi mở lần đầu, app nhập một lần các trường cần thiết từ JSON cũ. Bản ghi lỗi bị bỏ qua kèm cảnh báo. Dữ liệu và thông tin xác thực do phiên bản trước lưu vẫn ở nơi cũ. Xóa bản ghi mới chỉ tác động đến SQLite. Hãy thoát bản cũ kể cả dưới khay hệ thống trước khi sử dụng bản mới.

Hướng dẫn này áp dụng cho mã nguồn hiện tại. Các gói phát hành trước đây có thể vẫn dùng cơ chế chuyển phiên.

## Cài từ file DMG (macOS)

File cài có dạng `Antigravity Switcher_1.1.0_aarch64.dmg` trên máy Apple Silicon, hoặc `Antigravity Switcher_1.1.0_x86_64.dmg` trên máy Intel.

1. Tải và mở file `.dmg`.
2. Kéo **Antigravity Switcher** vào thư mục **Applications**.
3. Tháo đĩa (eject), rồi mở app từ `/Applications`.
4. Lần đầu macOS có thể chặn app chưa công chứng (notarize). Bấm chuột phải vào app, chọn **Open**, rồi xác nhận **Open**.
5. Nếu vẫn bị chặn, vào **System Settings → Privacy & Security** và chọn **Open Anyway**.
6. Hoặc chạy lệnh sau trong Terminal nếu Gatekeeper chặn:

```bash
sudo xattr -rd com.apple.quarantine "/Applications/Antigravity Switcher.app"
```

> **Mẹo:** Khi đóng cửa sổ, app vẫn tiếp tục chạy ngầm trên thanh menu (Menu bar tray). Thoát hẳn app bằng cách bấm chuột phải vào icon tray và chọn **Thoát**.

---

## Cài từ file EXE (Windows)

File cài có dạng `Antigravity Switcher_1.1.0_x64-setup.exe`.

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

Phát hành theo giấy phép [MIT License](LICENSE). Phần mềm được cung cấp nguyên trạng (*"AS IS"*), không kèm bất kỳ bảo đảm nào; tác giả và người đóng góp không chịu trách nhiệm đối với mọi rủi ro khóa tài khoản hoặc thiệt hại phát sinh trong quá trình sử dụng.
