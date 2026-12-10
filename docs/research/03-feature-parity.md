# 03 — Tính năng: bản desktop gốc và bản Android

> **NOTE** 2026-12-11. Danh sách tính năng lấy từ `README.md` (Features) và `docs/research/02-feature-inventory.md`. Trạng thái Android lấy từ những gì đã chạy trên Galaxy S25+ (release arm64) và emulator `s25plus_api36`, cộng với đọc code ở những chỗ chưa chạy. "Đã kiểm" nghĩa là đã thấy trên màn hình thật; còn lại ghi rõ là chưa kiểm.

## TL;DR

- **104 dòng ở §1–9.** ✅ 25 đã kiểm trên máy · ☑️ 36 có trong bản Android, chưa kiểm · 🟡 13 một phần · ❌ 18 chưa làm (làm được) · ⛔ 12 không thể hoặc không có nghĩa trên Android.
- Phần nghe nhạc cốt lõi đã chạy: phát, phát nền, điều khiển ở thông báo và màn hình khoá, đăng nhập Google, các trang Home, Khám phá, Tìm kiếm, Thư viện, playlist, album, nghệ sĩ, Now Playing, Cài đặt, đổi icon app.
- Nhiều tính năng dùng chung code với desktop (âm thanh, lời, tải xuống, Cùng nghe…) nên nhiều khả năng chạy, nhưng chưa thử trên điện thoại.
- Lỗ hổng lớn nhất còn lại: **kéo để sắp xếp** (playlist, hàng đợi), **A-B repeat** (chỉ mở bằng chuột phải), **clipboard** và **mở link** (cả hai mới chạy trong app, chưa ra hệ thống), **Nhận diện bài hát**.
- Không thể làm: Discord Rich Presence, phím tắt toàn hệ thống, khay hệ thống, tự mở khi bật máy, các thứ của cửa sổ desktop. Phần lớn đã có cách thay trên Android.

**Ký hiệu**

| | Nghĩa |
|---|---|
| ✅ | Có trên Android, đã kiểm trên S25+ hoặc emulator |
| ☑️ | Có trên Android (code chung hoặc đã nối), chưa kiểm |
| 🟡 | Một phần: chạy nhưng thiếu một đoạn, hoặc kém hơn desktop |
| ❌ | Chưa làm, làm được |
| ⛔ | Không thể hoặc không có nghĩa trên Android (ghi cái thay thế nếu có) |

## 1. Nghe và duyệt nhạc

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Home: Nghe lại, Quick picks, mix, chip tâm trạng | ✅ | Chip thành 1 hàng vuốt ngang; thẻ 140 pt |
| Khám phá: bảng xếp hạng, mới phát hành, tâm trạng | ✅ | Đã xem trang Khám phá; trang một tâm trạng chưa mở |
| Tìm kiếm: bài, album, nghệ sĩ, playlist; Top result | ✅ | Gợi ý và tìm gần đây ✅; "Xem tất cả" ☑️ |
| Menu của Top result | ❌ | Desktop chỉ mở bằng chuột phải, Top result không có ⋮ |
| Trang nghệ sĩ | ✅ | Nút xuống dòng, tiêu đề không đè nút |
| Trang album, playlist | ✅ | Ảnh bìa ở giữa, trên phần chữ |
| Thư viện: Playlist | ✅ | 2 cột |
| Thư viện: Bài hát, Đã thích, Album, Nghệ sĩ, Nhật ký, Tải lên, Tải xuống | ☑️ | Các tab có mặt, chưa mở từng tab |
| Podcast (chương trình, tập) | ☑️ | |
| Ô tìm trong danh sách, Sắp xếp | ☑️ | Thấy trên trang album, chưa dùng |
| Thích, Không thích, Bỏ thích (giữ để bỏ) | ☑️ | Hàng icon trong sheet menu bài hát |
| Lưu vào thư viện, ghim Speed dial | ☑️ | |
| Menu bài hát (15 mục), menu thẻ, menu playlist | ✅ | Thành bottom sheet, có ảnh và tên bài ở đầu |
| Chế độ Chọn và thanh thao tác (thêm vào playlist, thích, hàng đợi, tải) | ✅ | Thanh vừa màn hình; Back thoát chế độ Chọn |
| Chọn nhiều trong Nhật ký và Tải lên | ❌ | Desktop dùng Ctrl/Shift-click, không có nút Chọn |
| Tạo playlist, sửa playlist | ☑️ | |
| Ảnh bìa playlist tự chọn | 🟡 | Bút ở góc ảnh và bộ chọn file (SAF) đã nối, chưa chọn thử ảnh nào |
| Tải nhạc của mình lên | 🟡 | Bộ chọn file đã nối, chưa tải thử |
| Thả file vào cửa sổ để tải lên | ⛔ | Không có thả file; thay bằng bộ chọn file. Chia sẻ file vào app (share target) ❌ |
| Mô tả playlist, dialog Xem thêm | ☑️ | |
| Ẩn bài explicit, Restricted Mode | ☑️ | |

## 2. Phát nhạc

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Phát, tạm dừng, tua, bài kế, bài trước | ✅ | |
| Phát nền khi tắt màn hình hoặc chuyển app | ✅ | Foreground service `mediaPlayback` |
| Điều khiển ở thanh thông báo và màn hình khoá | ✅ | Trên S25+ bạn đã bấm thử phát, tạm dừng, bài kế, bài trước |
| Nút trên tai nghe, Bluetooth | ☑️ | Đi qua MediaSession, chưa thử |
| Hàng đợi: xem, autoplay | ✅ | Sheet Tiếp theo trong Now Playing |
| Hàng đợi: xoá hết, lưu thành playlist, chọn | ☑️ | Các nút đã có, chưa bấm |
| Kéo để sắp xếp hàng đợi và playlist | ❌ | Desktop tắt kéo bằng ngón tay; cần tay nắm kéo |
| Vuốt để xoá khỏi hàng đợi | ❌ | Đã có trong canvas, chưa làm |
| Radio bài hát, Shuffle, Smart shuffle, Lặp | ☑️ | |
| Gapless, tự sang bài kế, tải trước bài kế | ✅ | Bài tự chuyển khi app chạy nền |
| Crossfade | ☑️ | |
| A-B repeat | ❌ | Chỉ mở bằng chuột phải trên thanh tua; cần mục trong menu ⋯ |
| Hẹn giờ tắt | ☑️ | Có trong menu ⋯ của Now Playing |
| Bỏ khoảng lặng cuối bài | ☑️ | |
| Giữ màn hình sáng khi phát | ❌ | `src/awake.rs` không làm gì trên Android; cần `FLAG_KEEP_SCREEN_ON` |
| Chất lượng Opus ~256 kbps (Premium) / ~130 kbps | ✅ | Phát được; chưa đo bitrate |
| Bài hát thay cho video ca nhạc | ☑️ | |
| Chuyển sang xem video trong Now Playing | ☑️ | Đã đóng gói bộ giải mã openh264, chưa xem thử video |
| Toàn màn hình (Now Playing, video) | ❌ | Bản điện thoại chưa có nút vào; cần immersive mode |
| SponsorBlock (bỏ đoạn nói, quảng cáo) | ☑️ | |
| Phát ra loa AirPlay | 🟡 | Code mDNS có sẵn; Android có thể cần `MulticastLock`. Chưa thử |
| Nhận diện bài hát (đang phát ở app khác) | ❌ | Đang trả `Unsupported`; làm được bằng micro hoặc `AudioPlaybackCapture` (API 29+, cần người dùng đồng ý ghi màn hình) |
| Hoàn tác (Undo) ở toast | ☑️ | |

## 3. Âm thanh

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Chuẩn hoá âm lượng | ☑️ | Chạy trong pipeline âm thanh chung |
| EQ 10 băng, preset | ☑️ | |
| Tốc độ giữ cao độ, hoặc đổi cao độ theo tốc độ | ☑️ | Nút tempo có trên Now Playing |
| Dịch giọng (transpose) | ☑️ | |
| Âm lượng trong app | ☑️ | Trên điện thoại dùng phím âm lượng là chính |

## 4. Lời bài hát và giao diện

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Karaoke lời theo từng chữ (các nguồn Better Lyrics) | 🟡 | Tab Lời chạy, đã thấy "không có lời"; chưa thử bài có lời. Một nguồn cần Turnstile chạy tiến trình con: hỏng trên Android |
| Phiên âm, bản dịch, chỉnh lệch thời gian lời | ☑️ | Đặt về 0 bằng nhấp đúp ❌ (bấm ‹ › được) |
| Nền ảnh bìa chuyển động | ✅ | |
| Visualizer ở đáy Now Playing | ☑️ | |
| Liên quan, Bình luận trong Now Playing | ☑️ | Tab có rồi, chưa chụp |
| 30 theme, sáng/tối, kính mờ | ☑️ | Chưa đổi theme trên điện thoại |
| Font có sẵn trong app | ☑️ | Font cài trên máy: chưa biết có liệt kê được không |
| Màu nhấn: theo theme, hệ thống, tự chọn | ☑️ | |
| File `theme.conf` (wallust, pywal) | ⛔ | File nằm trong vùng riêng của app, người dùng không sửa được; không có wallust/pywal trên Android |
| Phóng to/thu nhỏ (zoom) | ☑️ | |
| 21 ngôn ngữ, nội dung theo vùng | ✅ | Đã chạy tiếng Việt và tiếng Anh |
| Icon app (10 kiểu) | ✅ | Mới làm; đã thử đổi trên emulator. Launcher Samsung chưa thử |

## 5. Tải xuống

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Tải bài `.m4a`/`.opus` có thẻ, ảnh bìa, lời | ☑️ | Chưa tải thử bài nào trên điện thoại |
| Album/playlist vào thư mục riêng, giữ playlist luôn tải | ☑️ | |
| Phát offline, Thư viện › Tải xuống | ☑️ | |
| Thư mục tải xuống | 🟡 | Mặc định nằm trong vùng riêng của app, app khác không thấy; chọn thư mục `Music` thì được nhưng chưa tải thử vào đó |
| Mở thư mục, Hiện trong thư mục | ❌ | `src/open.rs` gọi trình mở của desktop; cần `Intent.ACTION_VIEW` |

## 6. Cùng nghe và các dịch vụ khác

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Cùng nghe (jam tới 16 người) | 🟡 | Code mạng dùng chung; trang chưa mở và chưa chỉnh cho điện thoại |
| Mở jam bằng link (`ytm-rs://`, link https) | ❌ | Manifest chưa có intent filter |
| Chuyển từ Spotify | 🟡 | Đăng nhập Spotify đi qua WebView như Google; chưa chạy thử, trang chưa chỉnh |
| Scrobble Last.fm | 🟡 | Scrobble là HTTP thường; đăng nhập cần mở trình duyệt, việc này đang hỏng (xem §7) |
| ListenBrainz | 🟡 | Phải dán token; clipboard hệ thống chưa nối (xem §7), chỉ dán được qua bàn phím |
| Discord Rich Presence | ⛔ | Discord RPC đi qua IPC tới app Discord trên desktop; app Discord trên điện thoại không mở cổng đó ([Discord RPC](https://discord.com/developers/docs/topics/rpc)) |
| Stream Deck | ⛔ | Plugin chạy trên PC và nói chuyện với `127.0.0.1` của chính PC đó |

## 7. Hệ thống

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Đăng nhập Google | ✅ | WebView trong app |
| Điều khiển media của hệ thống (SMTC, MPRIS) | ✅ | Thay bằng MediaSession |
| Thông báo khi đổi bài | ✅ | Gộp vào thông báo media |
| Khay hệ thống, đóng xuống khay | ⛔ | Android không có khay; thay bằng thông báo media ✅ |
| Phím tắt toàn hệ thống | ⛔ | App thường không bắt được phím khi đang chạy nền (chỉ accessibility service). Thay bằng nút tai nghe/Bluetooth ☑️ |
| Phím tắt trong app | ☑️ | Chỉ có nghĩa với bàn phím rời; chưa thử |
| Command palette (Ctrl+K) | ❌ | Chỉ mở bằng bàn phím |
| Tự mở khi đăng nhập máy | ⛔ | Từ Android 10, app không được tự mở giao diện từ nền ([Background activity starts](https://developer.android.com/guide/components/activities/background-starts)) |
| Tự cập nhật | ❌ | Làm được: tải APK từ GitHub release rồi mở trình cài; cần quyền `REQUEST_INSTALL_PACKAGES` |
| Ghi chú phát hành | ☑️ | |
| Đường dự phòng yt-dlp (bài giới hạn tuổi khi không có Premium) | ❌ | App tải bản yt-dlp cho Linux x86-64, không chạy được trên điện thoại |
| Proxy riêng (HTTP, SOCKS5), luồng dự phòng | ☑️ | "Proxy hệ thống" trên Android chỉ đọc biến môi trường, gần như luôn trống |
| Copy link, mã jam, lời, phiên bản | ❌ | Trên Android egui-winit chỉ giữ clipboard trong app, nên không dán được sang app khác. Cần nối `ClipboardManager` qua bridge |
| Mở link trong trình duyệt | ❌ | `src/open.rs` giữ lại link và chạy trình mở của desktop. Cần `Intent.ACTION_VIEW` |
| Lưu mật khẩu, token | 🟡 | Lưu ra file trong vùng riêng của app, chưa dùng Android Keystore |
| Trình đọc màn hình | ❌ | Bạn đã cho hoãn (§1.C); cần GameActivity |
| Gõ tiếng Việt (bộ gõ ghép chữ) | 🟡 | NativeActivity không có IME composition; cần GameActivity |
| Log | 🟡 | Ghi ra file trong vùng riêng, không lên logcat |

## 8. Những thứ chỉ có trên cửa sổ desktop

| Tính năng (desktop) | Android | Ghi chú |
|---|---|---|
| Thanh bên thu gọn được | ✅ | Thay bằng 4 tab dưới đáy và sheet tài khoản |
| Thanh player dưới đáy | ✅ | Thay bằng mini player trên thanh tab |
| Mini player (dải nhỏ, viên thuốc, vuốt vào góc) | ⛔ | Là chế độ cửa sổ desktop. Thay bằng mini player trong app ✅; Picture-in-Picture cho video ❌ (làm được) |
| Thanh tiêu đề tự vẽ, Mica/Acrylic, luôn nằm trên | ⛔ | |
| Nút trên thumbnail ở taskbar | ⛔ | |
| Màn hình cảm ứng: vuốt cuộn, vuốt thanh player lên | ✅ | Đã sửa lỗi cú vuốt đầu tiên không ăn |

## 9. Thao tác chuột và bàn phím trên điện thoại

| Thao tác desktop | Android | Ghi chú |
|---|---|---|
| Chuột phải mở menu hàng, thẻ | ✅ | Nút ⋮ mở bottom sheet; giữ ngón tay cũng mở (egui long-touch) |
| Hiện khi rê chuột: nút ▶ trên thẻ, tim trên hàng chưa thích, × xoá khỏi hàng đợi | 🟡 | Đều có đường khác (mở thẻ rồi Phát, menu ›Thích, menu › Xoá). ▶ nhanh trên thẻ ❌ |
| Bút sửa ảnh bìa (hiện khi rê) | ✅ | Hiện sẵn ở góc ảnh |
| Tooltip là chỗ duy nhất có chữ (Tiếp tục từ…, lý do tải lỗi…) | ❌ | Chưa có chỗ hiện thay |
| Nhấp đúp (phát playlist ở thanh bên, video toàn màn hình) | ⛔ | Không cần trên điện thoại hoặc đã có nút thay |
| Lăn chuột chỉnh âm lượng, tua | ⛔ | Thay bằng thanh trượt và phím âm lượng |
| Shift+Enter: dán link vào hàng đợi | ❌ | Không có đường nào khác trên điện thoại |

## 10. Riêng bản Android (desktop không có)

| Tính năng | Trạng thái |
|---|---|
| 4 tab dưới đáy, mini player, sheet tài khoản | ✅ |
| Now Playing kiểu điện thoại: bài hát, sheet Tiếp theo/Lời/Liên quan | ✅ |
| Nút Back của Android: đóng sheet, chế độ Chọn, mục Cài đặt, Now Playing, trang trước, rồi đưa app về nền | ✅ |
| Nội dung tránh thanh trạng thái, thanh điều hướng và bàn phím | ✅ |
| Bộ chọn file, chọn thư mục (Storage Access Framework) | 🟡 Chọn thư mục ✅; chọn file chưa thử |
| Đổi icon launcher | ✅ emulator; Samsung chưa thử |
