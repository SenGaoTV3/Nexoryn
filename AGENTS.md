# AGENTS.md — Nexoryn | Windows 11 x64

## 1. Mục tiêu và phạm vi
Nexoryn là Desktop Hub nhẹ cho Windows 11 x64. Ưu tiên bảo toàn dữ liệu, khả năng điều khiển Windows, chức năng hiện có và mức tiêu thụ tài nguyên khi nghỉ. Có thể lấy cảm hứng từ Hyprland, Waybar, macOS, Rainmeter, Windhawk và MyDockFinder. Giữ bản sắc riêng của Nexoryn.

Đây là quy tắc duy trì dự án. Chỉ triển khai phần người dùng yêu cầu trong nhiệm vụ hiện tại. Các mô tả chức năng dưới đây là tiêu chí cần bảo toàn hoặc kiểm chứng khi chạm tới module liên quan. Đọc mã nguồn và test để xác định phần đã có. Không suy diễn rằng mọi chức năng mô tả đều đã hoàn thành.

- Trước khi sửa, xem trạng thái Git, hướng dẫn theo thư mục, script môi trường và luồng dữ liệu liên quan. Giữ nguyên thay đổi chưa commit của người dùng.
- Sao lưu riêng trước thay đổi lớn hoặc chuyển đổi cấu hình. Không tự xóa file, kể cả file tạm, cache hay dữ liệu WebView2. Không chạy lệnh dọn dẹp hoặc reset làm mất thay đổi. Chỉ thực hiện thao tác có nguy cơ mất dữ liệu khi người dùng đã cho phép cụ thể.
- Tận dụng kiến trúc hiện tại. Không viết lại toàn dự án, đổi stack hoặc thêm thư viện nặng chỉ để đổi giao diện. Không cắt tính năng để giảm RAM.
- Không tự thay đổi wallpaper, cấu hình toàn máy hay quyền chạy ứng dụng. Giữ nguyên các lựa chọn mà người dùng đã lưu.

## 2. Công nghệ, Lưu trữ & Hiệu năng
- Stack: **Tauri v2**, **Rust** (backend/system), **HTML/CSS/TypeScript** (UI).
- Dữ liệu cục bộ ưu tiên lấy trực tiếp từ Windows API và ứng dụng đang chạy. Không yêu cầu API key hay tài khoản cho tính năng cục bộ.
- **Lưu trữ trên ổ D (BẮT BUỘC):**
  - Toàn bộ toolchain/cache (`CARGO_HOME`, `RUSTUP_HOME`, `npm_config_cache`, `TEMP`/`TMP`, `target/`, dữ liệu `WebView2`) đặt trong thư mục tương đối bên trong dự án trên ổ D (ví dụ `.toolchain/`, `.cache/`, `.build/`, `.webview2/`).
  - Không sửa biến môi trường toàn máy, không xóa cache dùng chung của ứng dụng khác.
- **Lazy-load & Tài nguyên:**
  - Chỉ khởi tạo WebView/iframe dịch vụ web (YouTube, Facebook, Messenger, Discord) khi người dùng mở; giải phóng/dừng khi đóng.
  - Không giữ nhiều trình duyệt ngầm.
  - Đo và ghi nhận RAM/CPU ở 3 trạng thái: chạy nền, mở từng dịch vụ, và sau khi đóng dịch vụ.

## 3. Giao diện, Bố cục & Cửa sổ
- Cửa sổ không viền, nền trong suốt, mờ kính (acrylic/glass) tùy chỉnh độ mờ; chữ rõ trên mọi hình nền sáng/tối; ẩn cửa sổ widget khỏi taskbar.
- **Thanh trên cùng (bố cục Classic):** CPU, RAM, Download/Upload, thứ/ngày/tháng/giờ (`vi-VN`), thời tiết (địa điểm chỉnh được), các biểu tượng khay hệ thống đã ghim. Bấm ngày/giờ mở lịch tháng. Ở bố cục khác, có thể chuyển các mục sang widget, popup hoặc Control Center, giữ đường truy cập và tùy chọn hiển thị lại.
- **Dải bên trái (Dock):** Spotify, Discord, YouTube, Facebook (hỗ trợ ghim, bỏ ghim, sắp xếp lại).
- **Launcher / Tìm kiếm:** Mở bằng phím tắt toàn cục; hiện danh sách ứng dụng ngay dưới ô nhập, lọc khi gõ, chọn bằng chuột/mũi tên, `Enter` mở, `Esc` đóng.
- **Tương tác Widget:** Kéo thả, đổi kích thước, bật/tắt riêng từng widget, lưu bố cục vào `config.json`.
- **Chế độ cửa sổ:** Nằm dưới cửa sổ làm việc / Luôn nổi trên cùng / Bấm xuyên (`Ctrl+Shift+H`) / Ẩn-hiện hub. Luôn có menu System Tray để lấy lại quyền điều khiển.

## 4. Tích hợp Windows & Taskbar
- **Ẩn taskbar gốc:** Mặc định **giữ taskbar gốc**. Chỉ ẩn hoàn toàn (kể cả khi rê chuột sát mép) khi người dùng bật tùy chọn. Khôi phục trạng thái trước đó khi tắt chế độ hoặc thoát hub; có cơ chế **watchdog/recovery** để tự khôi phục nếu hub gặp sự cố.
- **Quyền truy cập hệ thống:** Start, Search, Network, Volume, Clock, Notifications.
- **Khay biểu tượng ẩn (Overflow Tray):** Nút mũi tên mở bảng biểu tượng ẩn theo bố cục Windows; hỗ trợ ghim biểu tượng lên thanh trên cùng. Kiểm chứng trực tiếp tương tác từng icon khi taskbar gốc bị ẩn.
- **Quick Settings:** Mở bảng cài đặt nhanh Windows (Wi-Fi, Bluetooth, Máy bay, Trợ năng, Tiết kiệm năng lượng).
- **Volume Mixer:** Chỉnh âm lượng tổng và từng ứng dụng có phiên âm thanh (Windows Core Audio) bằng thanh kéo hoặc con lăn chuột.

## 5. Thông tin hệ thống
- CPU (%), RAM (% và `đã dùng / tổng`), Mạng Download/Upload (`KB/s` hoặc `MB/s`).
- Thanh tiến trình mảnh, số gọn; mặc định cập nhật chỉ số động mỗi 1–2 giây khi đang hiển thị, **chỉ cập nhật DOM khi dữ liệu thực sự thay đổi**.
- Ngày giờ `vi-VN`, lịch tháng, thời tiết theo địa điểm tùy chỉnh.

## 6. Module ứng dụng & Phạm vi
*Ngoài phạm vi: TikTok đã bị loại khỏi dự án.*
Mỗi ứng dụng có nút chuyển chế độ ngay trên widget (tối thiểu có thể thu về biểu tượng).

- **Spotify & Media (Windows SMTC):**
  - Hiện tên bài/video, nghệ sĩ/kênh, nguồn phát, ảnh bìa, thời lượng, tiến trình. Hỗ trợ Play/Pause, Prev, Next, Seek (khi nguồn cho phép).
  - 3 chế độ: Biểu tượng / Thanh điều khiển gọn / Bảng mở rộng có lời bài hát. Tự thu gọn hoặc hiện chờ khi không có media.
  - **Lời bài hát:** Ưu tiên **LRCLIB** (khớp theo tên bài, nghệ sĩ, phiên bản, thời lượng). Nếu có nguồn dự phòng hợp lệ đã tích hợp, tự chuyển khi không khớp. Nếu chưa có, báo không tìm thấy lời. Chỉ dùng Musixmatch/Music Story khi có quyền truy cập. Đồng bộ theo vị trí phát thực tế (cập nhật khi tua/tạm dừng/tiếp tục/đổi bài), có bù độ lệch (offset). Không dùng lời thiếu mốc thời gian như lời đã đồng bộ.
- **YouTube:**
  - Chế độ web đầy đủ trong hub (không mở Chrome riêng).
  - Chế độ video gọn: video + điều khiển + visualizer phổ âm thanh trầm→cao (phát, tạm dừng, tua, chuyển video, chỉnh âm lượng khi trình phát cho phép).
  - Phóng to chỉ lấp đầy ô người dùng chọn, không chiếm toàn màn hình Windows.
  - Giữ video hiển thị khi phát bằng trình phát nhúng (không ẩn hẳn video để phát nền).
- **Discord:**
  - 3 chế độ: Biểu tượng / Bảng điều khiển mic & tai nghe / Xem stream (nếu được hỗ trợ).
  - Ưu tiên bật/tắt mic & tai nghe bằng phím tắt đã cấu hình trong Discord; hiện người đang nói khi có quyền truy cập.
  - Kiểm chứng riêng khả năng xem stream trực tiếp trong hub; **không** coi việc mở cửa sổ Discord ngoài là hoàn thành.
- **Facebook và Messenger:**
  - 2 chế độ riêng: Facebook web đầy đủ và Messenger kèm thông báo. Kiểm tra đăng nhập, duy trì phiên và thông báo thực tế.

## 7. Cấu trúc thư mục & Cài đặt
- Mỗi chức năng nằm trong thư mục riêng (logic + UI + cấu hình riêng):
  - `src/modules/<ten-module>/` (frontend)
  - `src-tauri/src/modules/<ten-module>/` (Rust backend)
- Một menu **Cài đặt tập trung** chia theo từng mục, chỉnh được: phông chữ, cỡ chữ, thông tin hiển thị, kích thước, độ mờ, vị trí, chế độ, phím tắt.
- Lưu toàn bộ vào `config.json` cục bộ (bố cục, mục đã ghim, trạng thái module, bấm xuyên) và **tương thích ngược** khi thêm field mới (`#[serde(default)]`).

## 8. Giao diện và tương tác
- Với Obsidian Glass, dùng ảnh tham chiếu của nhiệm vụ để xác định tỷ lệ và bố cục. Dựng component tương tác bằng dữ liệu thật. Không ghép ảnh mẫu thành giao diện hoặc dùng số liệu giả trong bản phát hành.
- Quản lý màu, độ mờ, cỡ chữ, khoảng cách, bo góc và animation bằng CSS variables dùng chung. Nền kính tối, viền mảnh, điểm nhấn cyan, chữ tiếng Việt dễ đọc. Có nền thay thế đủ tương phản khi tắt blur. Ưu tiên icon SVG cục bộ và font sẵn có.
- Bố cục Obsidian Glass ưu tiên logo, workspace và tìm kiếm bên trái, Dynamic Island giữa màn hình, thời tiết và điều khiển hệ thống bên phải. Dock nổi bên trái, đồng hồ và biểu đồ hệ thống ở hai góc dưới. Áp dụng theo các module đã bật. Giữ bố cục Classic và cấu hình cũ khi chuyển đổi.
- Dynamic Island mở rộng dưới Topbar mà không đổi vùng làm việc liên tục, không giành focus khi báo sự kiện. Thu gọn nhãn phụ và gom mục ít dùng vào menu khi thiếu chỗ. Không che nút thao tác hoặc chặn chuột ở vùng trong suốt.
- Dùng logical pixels theo DPI từng màn hình. Khi đổi DPI, rút màn hình hoặc khôi phục sau Sleep, giữ popup và widget trong vùng có thể thao tác. Không ghi đè bố cục màn hình rời chỉ vì màn hình tạm ngắt kết nối.
- Ưu tiên transform và opacity. Tôn trọng tùy chọn giảm chuyển động. Tránh blur toàn màn hình, animation khi bị che và vòng requestAnimationFrame lúc giao diện đứng yên.

## 9. Quản lý tài nguyên
- Dùng chung nguồn dữ liệu Rust giữa Topbar, widget, popup và Dynamic Island. Mỗi nguồn chỉ thu thập một lần theo nhu cầu. Hủy đăng ký khi đóng component. Ngừng tác vụ khi không còn bên sử dụng, trừ chức năng nền cần thiết như phục hồi Taskbar và phím tắt.
- Ưu tiên sự kiện SMTC, Core Audio, nguồn điện và cửa sổ. Khi cần polling, điều chỉnh theo trạng thái hiển thị, nguồn điện và profile. Cache thông tin phần cứng tĩnh, tránh truy vấn WMI nặng theo nhịp cập nhật CPU. Đồng hồ HH:mm chỉ cần đổi theo phút và khi giờ hệ thống thay đổi.
- Chỉ gửi dữ liệu thay đổi qua IPC. Giới hạn lịch sử biểu đồ, cache ảnh và lời nhạc. Tránh truyền lại ảnh bìa mỗi nhịp. Dừng timer, hủy request cũ, thu hồi object URL và giải phóng hook, handle, COM, GDI, tác vụ nền khi hết vòng đời.
- Ưu tiên dùng chung lớp hiển thị widget nếu phù hợp với z-order, DPI và click-through. Đo chi phí trước khi thêm WebView thường trú hoặc gom các cửa sổ. Giữ khả năng mở nhiều cửa sổ độc lập.
- Phân biệt thu gọn, ẩn, chuyển tab và đóng. Khi ẩn, chỉ thử suspend WebView nếu runtime hỗ trợ và có thể resume an toàn. Không ngắt cuộc gọi, stream, phát nhạc, truyền file hay thông báo cần duy trì. Khi đóng dịch vụ, giải phóng tài nguyên chạy nhưng giữ hồ sơ đăng nhập.
- Chỉ chia sẻ WebView2 Environment khi phù hợp với cách ly phiên và quyền truy cập. Không cấp quyền IPC đặc quyền cho nội dung web bên ngoài. Không lưu cookie, token hoặc mật khẩu vào config, theme hay log.
- Khi hỗ trợ Gaming Mode hoặc Battery Saver, giảm tác vụ trang trí trước. Khôi phục đúng cấu hình trước đó khi thoát, giữ các thay đổi người dùng vừa thực hiện. Tránh đánh thức GPU rời chỉ để đọc chỉ số.

## 10. Tương thích và phục hồi
- Khi mở rộng config, kiểm tra đọc cấu hình cũ và ghi lại mà vẫn giữ phím tắt, ghim, vị trí, theme và tùy chọn từng module. Nếu đọc lỗi, giữ file gốc, báo lỗi và dùng mặc định tạm trong bộ nhớ. Không ghi mặc định đè lên cấu hình lỗi.
- Theme nhập vào chỉ chứa dữ liệu được kiểm tra kiểu và giới hạn giá trị. Không thực thi mã từ theme.
- Ưu tiên Windows API được hỗ trợ. Cô lập phần phụ thuộc phiên bản Windows, kiểm tra khả năng hỗ trợ và cung cấp đường truy cập thay thế như Task View hoặc Quick Settings. Không inject DLL vào Explorer hay ứng dụng khác.
- Kiểm tra phục hồi Taskbar và vùng làm việc khi ẩn hub, thoát, crash hoặc Explorer khởi động lại. Giữ watchdog và script phục hồi thủ công. Không tắt đường khôi phục cuối cùng khi bật click-through.
- Lỗi riêng lẻ như mất mạng, thiếu cảm biến, trùng phím tắt, mất thiết bị âm thanh hay thiếu quyền không được làm sập hub. Hiện N/A khi không có dữ liệu. Không gán TZ01 thành CPU Package khi chưa xác minh.

## 11. Triển khai và kiểm chứng
1. Xác định hành vi ban đầu và các luồng có thể bị ảnh hưởng. Với thay đổi hiệu năng, đo trước khi sửa nếu có môi trường phù hợp. Triển khai theo từng phần chạy thử được, tự tiếp tục trong phạm vi đã giao.
2. Dùng script ổ D, package manager và lệnh có trong repo. Sau từng bước lớn, chạy kiểm tra liên quan. Với thay đổi xuyên cả frontend và backend, chạy typecheck, frontend build, cargo check, cargo test, cargo clippy và Tauri Release build nếu môi trường hỗ trợ. Không xóa hoặc làm yếu test để đạt PASS.
3. Kiểm thử hồi quy theo thay đổi. Với UI, so ảnh thật với mẫu ở DPI 100%, 125%, 150%, 200% khi có thể. Kiểm tra focus, hit-test, nhiều màn hình và fullscreen. Với dịch vụ, thử mở đồng thời, đổi tab, thu gọn, đóng và mở lại. Phân biệt mở được trang với xác minh được stream, mic, đăng nhập, thông báo, visualizer và lời đồng bộ.
4. Đo hiệu năng trên bản Release cùng máy, cùng cấu hình và cùng thời gian ổn định. So sánh trước/sau khi nghỉ, bật widget và media, mở từng dịch vụ và sau khi đóng. Với thay đổi vòng đời, lặp nhiều chu kỳ mở/đóng và theo dõi xu hướng bộ nhớ, số WebView, thread, handle.
5. Ghi CPU trung bình, Private Working Set và Private Bytes riêng cho tiến trình ứng dụng và nhóm WebView2 liên quan. Ghi rõ cửa sổ đo, cách xác định tiến trình và giới hạn của phép đo. Không cộng trùng bộ nhớ chia sẻ, không ép trim để làm đẹp số liệu. Ngân sách hiệu năng là mục tiêu, chỉ kết luận bằng số đo.
6. Báo ngắn gọn file đã sửa, kiểm tra đã chạy, lỗi còn lại, số đo nếu có và đường dẫn build nếu đã tạo. Ghi rõ phần chưa xác minh trên Windows thật. Không dùng kết quả test cũ để xác nhận bản mới. Nếu trở ngại buộc thay đổi phạm vi, báo trước khi đổi hướng và tiếp tục các phần độc lập.
