# Nexoryn

**Nexoryn là thanh điều khiển desktop cho Windows 11 x64.** Bạn có thể tìm ứng dụng, xem thông số máy, điều khiển nhạc và mở các dịch vụ web ngay trên desktop. Giao diện dùng Tauri 2, TypeScript và CSS. Rust phụ trách cửa sổ, dữ liệu hệ thống và tích hợp Windows.

[Chạy lần đầu](#chạy-lần-đầu) · [Cách dùng](#cách-dùng) · [Dynamic Island](#dynamic-island) · [Khôi phục taskbar](#khôi-phục-taskbar) · [Build và kiểm thử](#build-và-kiểm-thử) · [Dữ liệu và quyền riêng tư](#dữ-liệu-và-quyền-riêng-tư)

## Chạy lần đầu

> **Đặt toàn bộ dự án trên ổ D.** Ứng dụng tìm thư mục gốc theo `dev-env.ps1` và `Nexoryn/src-tauri`. Hãy giữ hai tệp thực thi trong cây thư mục sau khi build.

### Chuẩn bị

- Windows 11 x64, PowerShell, Git và Microsoft Edge WebView2 Runtime.
- Visual Studio Build Tools với **Desktop development with C++**, MSVC x64 và Windows SDK.
- Node.js kèm npm. Dùng Node.js 24 trở lên để chạy trực tiếp các bài kiểm thử nhập mô-đun TypeScript.
- Bộ cài Rust cho Windows x64 MSVC từ [rustup.rs](https://rustup.rs/). Nếu đã có `.tools/cargo/bin/cargo.exe` trong dự án thì có thể bỏ qua bộ cài.

Mở PowerShell và dùng tài khoản GitHub có quyền đọc kho riêng tư. Chọn một thư mục mới hoặc còn trống.

```powershell
git clone https://github.com/SenGaoTV3/Nexoryn.git "D:\Nexoryn App"
Set-Location "D:\Nexoryn App"
. .\dev-env.ps1
```

Đặt bộ cài tại `.tools\rustup-init.exe` rồi chạy từ thư mục gốc.

```powershell
.\run-dev.ps1
```

Lần đầu, script cài Rust cục bộ nếu cần, tải các gói npm, tạo giao diện, build tiến trình khôi phục taskbar và khởi động Nexoryn. Cần mạng để tải phụ thuộc. Khi sửa TypeScript hoặc CSS, hãy thoát Nexoryn rồi chạy lại lệnh để đóng gói giao diện mới.

`dev-env.ps1` chỉ thiết lập môi trường cho phiên PowerShell hiện tại và tiến trình con. Cargo, rustup, cache npm và tệp tạm nằm trong `.tools/`. Sản phẩm build nằm ở `Nexoryn/target/`. Script không sửa PATH toàn máy.

## Cách dùng

| Thao tác | Kết quả |
| --- | --- |
| Nhấp trái logo Nexoryn | Mở Trung tâm điều khiển trong Obsidian Glass và Minimal. Trong Classic, mở Cài đặt. |
| Nhấp phải logo | Mở Cài đặt. |
| `Ctrl + Space` | Mở hoặc đóng Launcher. Gõ tên có dấu hoặc không dấu, dùng ↑ ↓ và Enter để mở ứng dụng. |
| `Ctrl + Shift + H` | Bật hoặc tắt bấm xuyên. Có thể đổi phím trong **Cài đặt → Phím tắt**. |
| Nhấp trái biểu tượng Nexoryn trong khay Windows | Mở Cài đặt và tắt bấm xuyên. |
| Nhấp phải biểu tượng trong khay | Hiện hoặc ẩn hub, điều chỉnh cửa sổ, khôi phục taskbar hoặc thoát hẳn. |
| `Esc` | Đóng bảng đang thao tác. |

Launcher lấy ứng dụng từ Start Menu và danh mục ứng dụng của Windows. Dùng nút làm mới sau khi cài ứng dụng mới. Tệp EXE độc lập chưa có lối tắt trong danh mục có thể không xuất hiện.

### Thanh trên, Dock và widget

- **Thanh trên** dùng Windows AppBar để dành chỗ phía trên cửa sổ làm việc. Có thể chuyển desktop ảo, xem thời tiết, trạng thái mạng, pin, âm lượng và mở Trung tâm điều khiển. Nếu Windows không cung cấp danh sách desktop, Nexoryn hiển thị Task View.
- **Bố cục** có ba lựa chọn Obsidian Glass, Minimal và Classic. Trong **Cài đặt → Theme và bố cục**, kéo các hàng để sắp xếp, chọn vị trí rồi bấm **Áp dụng**. Ví dụ, để xem tốc độ tải xuống và tải lên ở góc phải, bật Mạng trong **Thanh thông tin** rồi đặt **Lưu lượng → Phải**. Có thể nhập hoặc xuất theme JSON.
- **Dock** tách cửa sổ Windows bên trái và dịch vụ tích hợp bên phải. Rê sát cạnh để mở khi bật tự ẩn. Kéo để đổi thứ tự, nhấp phải để bỏ ghim và dùng **Dock và dịch vụ** để ghim lại. Bấm biểu tượng dịch vụ lần nữa để đóng riêng cửa sổ đó.
- **Widget** gồm đồng hồ, thông số hệ thống và nhạc. Chọn **Trung tâm điều khiển → Sắp xếp desktop**, kéo đến vị trí mong muốn rồi chọn **Xong · Khóa vị trí**. Nội dung tự căn trái, giữa hoặc phải theo vị trí. Giữ Alt để bỏ căn khi kéo. Vị trí được lưu theo màn hình.
- **Lối tắt desktop** có thể ghim từ menu chuột phải trong Launcher. Nexoryn quản lý các lối tắt này riêng, giữ nguyên bố cục biểu tượng của Explorer.

### Thông tin máy, lịch và thời tiết

| Mục | Dữ liệu và thao tác |
| --- | --- |
| Hệ thống | Theo dõi CPU, RAM, GPU và đồ thị gần đây. Khóa widget rồi rê lên từng hàng để xem chi tiết. Cảm biến không có dữ liệu sẽ hiện N/A. |
| Mạng | Tốc độ tải xuống và tải lên tự đổi đơn vị KB/s hoặc MB/s. |
| Lịch | Bấm ngày giờ để xem lịch tháng, âm lịch Việt Nam, ngày lễ và ngày thuộc tháng liền kề. Lịch không xác định ngày nghỉ bù. |
| Thời tiết | Đổi địa điểm ở **Thanh thông tin**, mặc định là Cần Thơ. Bấm nhiệt độ để xem dự báo theo giờ, ngày mai, UV, nhiệt độ cảm nhận, gió, độ ẩm, tầm nhìn và áp suất. |

### Dynamic Island

Trong **Cài đặt → Nhạc và âm thanh**, bật Media và chọn **Thanh điều khiển**. Đặt Media ở giữa thanh trên trong bố cục Obsidian Glass hoặc Minimal.

| Chế độ Dynamic Island | Khi nào thẻ nhạc mở? |
| --- | --- |
| Tự động | Hiện tạm khi đổi bài, có thông báo hoặc rê chuột lên thẻ, sau đó thu gọn. |
| **Luôn hiện khi có nhạc** (mặc định) | Giữ mở khi Windows báo đang phát. Tự thu khi tạm dừng hoặc hết phiên phát, mở lại khi tiếp tục. |
| Luôn hiện | Giữ mở cả khi tạm dừng. Khi chưa có phiên phát, hiển thị thẻ chờ. |

Thông báo âm lượng, nguồn điện và đổi bài có thể tạm thay nội dung thẻ. Việc nhận diện nhạc dựa trên phiên phát Windows SMTC. Ứng dụng chỉ phát âm thanh mà không công bố phiên SMTC có thể không kích hoạt thẻ.

### Nhạc, lời bài hát và âm lượng

- Nhấn ảnh bìa hoặc tên bài để mở bảng nhạc. Các nút phát, tạm dừng, chuyển bài và tua phụ thuộc quyền điều khiển do trình phát cung cấp.
- Lời có mốc thời gian chạy theo vị trí phát. Lời thường có nhãn riêng. Tùy chọn **Bù thời gian lời** điều chỉnh từ −5 đến +5 giây, mỗi bước 100 ms. Giá trị dương đưa lời lên sớm hơn.
- Bấm biểu tượng loa để mở bộ trộn Windows Core Audio. Kéo thanh trượt hoặc cuộn con lăn để chỉnh âm lượng tổng hay từng phiên, bấm loa để tắt tiếng. Thay đổi có hiệu lực trực tiếp trên thiết bị phát mặc định.

### Dịch vụ tích hợp

| Dịch vụ | Hành vi và giới hạn |
| --- | --- |
| Spotify | Mở bảng Media và điều khiển phiên SMTC hiện tại. Windows có thể chọn phiên khác như trình duyệt. |
| YouTube | Tìm video trong trang web đầy đủ hoặc chuyển sang Video gọn. Video phóng to trong khung. Phổ âm thanh cần trình phát cấp luồng âm thanh. Shorts và nội dung được bảo vệ có thể hạn chế tính năng này. |
| Discord | Đặt phím tắt mic và tai nghe trùng với Toggle Mute và Toggle Deafen của Discord desktop. Tab Xem stream dùng Discord Web, phụ thuộc đăng nhập và quyền của kênh. |
| Facebook và Messenger | Chuyển giữa bảng tin và tin nhắn trong cùng cửa sổ. Số chưa đọc và thông báo phụ thuộc vào trang, quyền WebView2 và phiên đang mở. |

Mỗi dịch vụ web được tạo khi mở. Có thể giữ nhiều cửa sổ hoạt động cùng lúc. Đóng từng cửa sổ để giải phóng trang tương ứng. Một số luồng đăng nhập qua cửa sổ phụ, chuyển hướng ngoài dịch vụ hoặc phát trực tuyến có thể bị giới hạn.

## Khôi phục taskbar

Mặc định, Nexoryn giữ taskbar Windows. Khi bật **Cài đặt → Taskbar và khay → Ẩn taskbar Windows**, lựa chọn này được lưu cho lần mở sau. Chọn **Khôi phục taskbar ngay** để tắt chế độ ẩn. Khả năng đọc và tương tác với từng biểu tượng khay phụ thuộc phiên bản Explorer và ứng dụng sở hữu biểu tượng.

Giữ `nexoryn-guard.exe` cùng thư mục với `nexoryn.exe`. Tiến trình guard theo dõi hub và khôi phục taskbar nếu hub gặp sự cố. Nếu cả hai tiến trình đều bị dừng và taskbar vẫn ẩn, chạy lệnh sau từ thư mục gốc.

```powershell
powershell.exe -NoProfile -File .\restore-taskbar.ps1
```

## Build và kiểm thử

Chạy các lệnh sau từ thư mục chứa `dev-env.ps1`. Sau khi chuẩn bị bộ cài Rust như phần đầu, dùng `-Check` để khởi tạo công cụ, tạo giao diện và kiểm tra Rust mà không mở ứng dụng. Dùng `-Build` để build bản debug.

```powershell
.\run-dev.ps1 -Check
.\run-dev.ps1 -Build
```

### Bản Release

Thoát Nexoryn nếu đang chạy đúng tệp EXE cần thay thế. Build giao diện trước khi biên dịch Rust vì Tauri đóng gói nội dung từ `Nexoryn/ui/`.

```powershell
. .\dev-env.ps1
Push-Location .\Nexoryn
try {
    npm.cmd run build
    if ($LASTEXITCODE) { throw "Frontend build failed" }
    cargo build --release --locked --manifest-path src-tauri\Cargo.toml
    if ($LASTEXITCODE) { throw "Release build failed" }
} finally {
    Pop-Location
}
.\Nexoryn\target\release\nexoryn.exe
```

Bản Release tạo hai tệp thực thi trong `Nexoryn/target/release/`. Dự án hiện chạy trực tiếp từ cây thư mục trên ổ D.

### Kiểm thử tự động

Sau khi chạy `.\run-dev.ps1 -Check`, dùng các lệnh sau để kiểm tra lịch, bố cục, logic widget và các mô-đun Rust.

```powershell
. .\dev-env.ps1
node --test .\Nexoryn\tests\calendar.test.mjs .\Nexoryn\tests\obsidian.test.mjs
cargo test --locked --manifest-path .\Nexoryn\src-tauri\Cargo.toml
cargo clippy --locked --all-targets --manifest-path .\Nexoryn\src-tauri\Cargo.toml
```

Kiểm thử bố cục tùy chọn dùng Chrome và Playwright Core với dữ liệu mô phỏng. Nếu Chrome nằm ngoài vị trí mặc định, đặt `$env:NEXORYN_CHROME` thành đường dẫn tới `chrome.exe` trong phiên PowerShell đang dùng.

```powershell
. .\dev-env.ps1
npm.cmd install --prefix .\.tools\ui-lab playwright-core --no-audit --no-fund
node .\Nexoryn\tests\layout-smoke.cjs
```

### Hiệu năng

Trong **Theme và bố cục**, có thể chọn Balanced, Performance, Battery Saver hoặc Gaming. Gaming có thể ẩn Dock, widget và cả thanh trên tùy thiết lập. Nếu giao diện biến mất khi chạy toàn màn hình, kiểm tra tùy chọn tự chuyển chế độ.

- `.\measure.ps1` đo tiến trình đang chạy và nhóm tiến trình con liên quan. Kết quả lưu trong `.tools/obsidian-measure.csv`.
- `.\test-obsidian.ps1 -Case cycles` chạy thử vòng đời cửa sổ trên bản Release, dùng hồ sơ `BenchData/`.
- `.\test-obsidian.ps1 -Case services` mở lần lượt các dịch vụ web để đo. Thử nghiệm này cần kết nối mạng và không xác nhận khả năng đăng nhập, nhận thông báo hoặc xem stream.

## Dữ liệu và quyền riêng tư

| Vị trí | Nội dung |
| --- | --- |
| `Data/config.json` | Phím tắt, vị trí widget, địa điểm thời tiết, ghim, chế độ nhạc và các thiết lập cục bộ. Cấu hình cũ nhận giá trị mặc định cho trường mới. |
| `Data/WebView2/` | Hồ sơ các cửa sổ nội bộ. |
| `Data/WebView2-Services/` | Phiên đăng nhập, cookie và dữ liệu trang web. Đóng cửa sổ có thể giữ phiên để dùng lại. |
| `TestData/`, `BenchData/` | Hồ sơ thử nghiệm và nhật ký đo. |
| `Themes/` | Các tệp theme xuất cục bộ. |

Các thư mục trên được loại khỏi Git. Hãy lưu bản sao riêng của `Data/config.json` trước khi đổi máy nếu cần giữ bố cục. Tránh chia sẻ hồ sơ WebView2, log hoặc ảnh chụp chứa thông tin tài khoản.

- Khi bật thời tiết, Nexoryn dùng tên địa điểm và tọa độ để truy vấn [Open-Meteo](https://open-meteo.com/).
- Khi mở lời bài hát, thông tin bài, nghệ sĩ, album và thời lượng được gửi tới [LRCLIB](https://lrclib.net/) để tìm bản phù hợp.
- Dịch vụ web kết nối tới trang tương ứng khi mở. Tài khoản và quyền truy cập do từng dịch vụ quản lý.

## Cấu trúc mã nguồn

```text
Nexoryn/
├── src/
│   ├── main.ts              Điểm vào giao diện theo từng cửa sổ
│   └── modules/             Thanh trên, Dock, widget, dịch vụ và Cài đặt
├── src-tauri/
│   ├── src/main.rs          Khởi tạo Tauri và đăng ký lệnh
│   ├── src/modules/         Win32, SMTC, Core Audio, AppBar, guard và cấu hình
│   ├── capabilities/        Quyền cho cửa sổ nội bộ
│   ├── icons/               Biểu tượng ứng dụng
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/                   Kiểm thử logic và giao diện
├── ui/                      HTML, tài nguyên tĩnh và đầu ra esbuild
└── package.json
```

Các script PowerShell ở thư mục gốc quản lý môi trường, build, đo hiệu năng và khôi phục taskbar. `package-lock.json` và `Cargo.lock` được quản lý cùng mã nguồn để giữ phiên bản phụ thuộc. Xem [AGENTS.md](AGENTS.md) để biết quy ước khi sửa dự án.
