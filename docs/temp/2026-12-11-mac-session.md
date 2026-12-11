# Phiên 2026-12-11 (máy Mac): giao diện điện thoại mượt hơn

> [!NOTE]
> Ghi lại để phiên sau làm tiếp mà không phải dò lại. Yêu cầu gốc nguyên văn: `docs/requirements.md` §1.E.
> Nghiên cứu: `docs/research/04-motion-and-spotify.md`. Nợ chất lượng: `docs/quality-debt.md`.

## 1. Yêu cầu

- Chỉnh giao diện bản Android trên S25+ cho mượt: vị trí nút ⋮ và thao tác vuốt đang "dị".
- Lấy **Spotify** làm chuẩn tham chiếu (anh Bình gõ nhầm thành "Shopify", sau đó xác nhận là Spotify). Chuyển động phải mượt như iOS.
- Danh sách sửa A1–A5, B1–B4, C1–C4 được duyệt cùng thứ tự làm: B1 → C1 → A → C2–C4 → B2, B3 → B4.
- Sau đó anh yêu cầu thêm:
  - sửa lỗi kẹt ở màn hình splash;
  - sửa cột trống ở mép phải màn hình;
  - sửa lỗi cuộn bị hỏng và giật.

## 2. Môi trường

- **Build trên Mac** (`android/build.sh` đã sửa để chạy được trên macOS):
  ```sh
  ANDROID_HOME=$HOME/Library/Android/sdk JAVA_HOME=$(brew --prefix openjdk)/libexec/openjdk.jdk/Contents/Home \
  PATH=$JAVA_HOME/bin:$PATH ABIS=arm64-v8a PROFILE=release android/build.sh
  ```
- **Key ký app:** `~/.android/debug.keystore`, SHA-256 `9D32…D62D`, giống nhau trên Mac và máy WSL.
  - Key cũ của WSL (`6b70…`) đã bị ghi đè trong lúc chép qua lại giữa hai máy và không còn nữa.
  - Vì vậy app trên S25+ đã phải gỡ rồi cài lại một lần, và anh đã đăng nhập lại.
- **Kết nối điện thoại:** gỡ lỗi không dây.
  - Mac đã ghép đôi với máy; địa chỉ và cổng thay đổi theo từng lần, nên phải hỏi anh.
  - Dùng biến `ANDROID_SERIAL`, vì zsh không tách được `adb -s` khi để trong một biến.
- **Trước mỗi lần chạm hoặc vuốt bằng adb:** kiểm tra `dumpsys window | grep mCurrentFocus` thấy đúng ytm-rs.
  - Một lần chạm mù đã mở cuộc trò chuyện Messenger riêng của anh.
  - Script hỗ trợ thao tác có kèm bước chặn này.
- **Đo độ mượt:**
  - `screenrecord` chỉ ghi khi hình thay đổi, nên khoảng cách giữa các khung trong video = khoảng cách giữa các khung app thực sự vẽ.
  - Đọc thời điểm của từng khung bằng AVFoundation (ffmpeg cài qua Homebrew đang hỏng), rồi so lệch vị trí giữa các khung để ra quãng đường nội dung đi.
  - `gfxinfo` và `SurfaceFlinger --latency` không cho số liệu với app NativeActivity.

## 3. Đã làm (đã push lên `origin/android`)

| Commit | Nội dung |
|---|---|
| `190a67d` | `build.sh` build được trên macOS |
| `8ef844f` | Nghiên cứu Spotify (Encore) và chuyển động iOS, kèm nguồn |
| `71153d8` | Now Playing bám theo ngón tay (`src/ui/pull.rs`): lò xo tắt dần tới hạn 0,5 s, giữ tốc độ ngón tay lúc buông, quyết định đóng/mở theo vị trí dự đoán sau khi trôi. Đồng thời hết lỗi vuốt lên ở mini player không ăn (B1) |
| `54dfdd7` | Nút ⋮: bỏ ở tên mục và thẻ (nhấn giữ để mở menu); dòng bài chỉ còn ảnh, tên, nghệ sĩ và ⋮ (vùng bấm 48 dp); ⋮ dọc ở Now Playing; đầu trang playlist gọn một hàng với nút Play tròn; ngưỡng nhấn giữ 0,4 s |
| `ddae843` | Menu dạng bottom sheet và ngăn Tài khoản kéo được bằng tay (bottom sheet có thanh kéo) |
| `c509202` | Thanh trên cùng có nền khi cuộn; tên playlist/album hiện lên thanh khi đã cuộn qua phần đầu trang |
| `d410c98` | Vuốt ngang: mini player để đổi bài; dòng bài để thêm vào hàng chờ; trong hàng chờ vuốt trái để xóa. Chỉ nhận cú chạm bắt đầu trên đúng lớp giao diện đang ở trên cùng |
| `966de09` | Hàng chờ có tay nắm ≡ để kéo đổi thứ tự; thả đúng chỗ kể cả khi đã nhấc ngón tay |
| `f420321` | Sửa lỗi do mình gây ra: lướt kệ "Heard in Shorts" làm thêm hàng loạt bài vào hàng chờ |
| `3b900c4` | Kệ và trang trôi tiếp theo tốc độ ngón tay sau khi buông (hằng số thời gian 0,5 s) |
| `4bd3059`, `17b9569` | Bỏ cột trống ở mép phải: lề phải 16 pt, thẻ kế tiếp ló ra ở mép. Bản đầu (bọc kệ trong một Ui con) làm hỏng cuộn; `17b9569` đã sửa |
| `5555f38` | Hết kẹt ở splash: activity mới trong tiến trình cũ thì app được mở lại trong tiến trình mới (`Restart.java`). Bổ sung `configChanges` |
| `7392a0b` | Xin hệ thống giữ 120 Hz cho cửa sổ app (`ANativeWindow_setFrameRate`, tìm hàm lúc chạy để máy cũ vẫn chạy được) |
| các commit `docs` | `quality-debt.md` (đã trả, nợ mới) |

Khi ghép với 2 commit chưa push bên WSL (về yt-dlp), yêu cầu yt-dlp giữ số **1.D**, yêu cầu giao diện chuyển thành **1.E**.

## 4. Đã kiểm trên S25+

- **Now Playing:**
  - kéo chậm thì sheet theo tay, buông ra tự trở về;
  - vuốt nhanh lên thì mở, vuốt nhanh xuống thì đóng;
  - kéo thanh tua nhạc và cuộn Up next không làm nó đóng;
  - quay video từng khung khi đóng và mở thấy đều, không giật.
- **Menu và ngăn Tài khoản:** kéo và vuốt nhanh để đóng đều được.
- **Nhấn giữ:** mở menu ở tên mục, thẻ và dòng bài mà không phát bài.
- **Vuốt ngang:**
  - mini player chuyển sang bài sau;
  - dòng bài được thêm vào hàng chờ, có thông báo;
  - vuốt trái trong hàng chờ thì xóa, có nút Hoàn tác;
  - kéo tay nắm đổi được thứ tự.
- **Kệ:**
  - lướt kệ không còn làm thêm bài vào hàng chờ;
  - sau khi buông, kệ trôi tiếp với tốc độ khớp ngón tay (đo ở 120 khung/giây).
- **Splash:**
  - ép tạo lại activity (`am start --activity-clear-task`) thì app mở lại trong tiến trình mới trong khoảng 1 giây;
  - cài đè bản mới rồi mở thì app lên bình thường.
- **Cuộn sau `17b9569`:** vuốt dọc bắt đầu trên kệ đã cuộn được trang.
- **Phần vật lý chuyển động:** 11 unit test trong `src/ui/pull.rs`, chạy trong một crate tạm, chỉ phụ thuộc egui.

## 5. Còn mở

1. **Vẫn lag sau khi nhấc tay** (anh đã phàn nàn):
   - lúc còn chạm app vẽ 120 khung/giây, nhấc tay ra thì còn 60, dù màn hình vẫn 120 Hz và hệ thống đã nhận lá phiếu 120 Hz;
   - giả thuyết: hết tăng tốc CPU/GPU theo cú chạm, mỗi khung tốn hơn 8,3 ms;
   - trang trôi tiếp chỉ bằng khoảng 45% tốc độ ngón tay, có thể cũng do nguyên nhân này;
   - bước tiếp đề xuất (**chờ anh duyệt**): đo chi phí mỗi khung (nền động, kính mờ, dựng chữ), giảm chi phí, sau đó mới tính đến ADPF.
2. Mở lại sau khi activity bị hủy thì nhạc đang phát dừng (đánh đổi của cách sửa splash).
3. Trang Thư viện và trang playlist với lề mới chưa xem lại trên máy.
4. Kệ dừng tự do ở bất kỳ đâu, chưa bắt vào đầu cột; đã hỏi anh có muốn bắt vào đầu cột không.
5. "Hide this section" chưa có bản dịch tiếng Việt (có từ trước).
6. `docs/research/03-feature-parity.md` chưa cập nhật: kéo để đổi thứ tự hàng chờ giờ đã có.
7. Lúc thử, đã thêm và xóa vài bài trong hàng chờ của anh.

## 6. Bài học

- Sửa bố cục xong phải **thử cuộn** trên máy, không chỉ xem ảnh chụp: bản `4bd3059` trông đúng nhưng làm hỏng cuộn.
- Thêm thao tác vuốt mới thì kiểm cả chỗ nó nằm trong một vùng cuộn ngang (lỗi hàng loạt thông báo thêm vào hàng chờ).
- egui dựa vào id của Ui cha để lưu trạng thái cuộn: bọc vùng cuộn vào Ui con là đổi id.
