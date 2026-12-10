# Requirements: ytm-rs for Android

> [!IMPORTANT]
> Read this whole file before writing code. §1 is verbatim and never edited; a new
> requirement gets a new dated entry at the top. If a change contradicts §1, stop and ask.

## 1. Verbatim

### 1.E — 2026-12-11 (smooth phone layout on the S25+: ⋮ placement, swipes; follow Spotify; motion as smooth as iOS)

> Alo bạn ơi, bạn đọc code repo này, sau đó giúp t điều chỉnh lại giao diện bản mobile mà chúng ta đang dùng một cách mượt mà nhé. Hiện tại có nhiều chi tiết chạy trên điện thoại android mà nó khá là dị về layout (như vị trí các nút 3 chấm, hay là thao tác vuốt...). T đã kết nối máy điện thoại S25+ của t vào và bật debugging qua USB rồi đó.

> Anh cho phép đó, em cứ xử lý thật chuẩn vào nhé. Còn việc giao diện như thế nào, cần xử lý ở đâu, thì bạn học từ Shopify chẳng hạn, research nó thật kỹ, từng chuyển động các thứ thì phải mượt mà như iOS luôn ấy. Chắc họ cũng có design guide hoặc design system ở đâu đó chứ.

> 2. Ừ là Spotify đấy.

### 1.D — 2026-12-11 (keep the yt-dlp fallback on Android)

> T vẫn muốn có đường yt dlp cho nó chuẩn chỉ ấy. T tưởng điện thoại Android nhưu S25+ thì cũng phải có nhân linux chứ nhỉ, sao lại không chạy được ta

### 1.C — 2026-12-10 (phone layout like Spotify, nothing lost; background playback with notification controls; Google sign-in through mobile UI; file pickers; screen reader later; Android only, ultra-light)

> Ừm, kiểm tra kỹ lại cách dân chuyên design layout cho điện thoại (kiểu spotify ấy vì app đó gần cái hướng của mình nhất), và cấu trúc lại giao diện hiện tại (đừng có làm mất tính năng gì của nó nhé, mọi thứ phải thật intuitive và được research kỹ càng). T cũng cần nó có thể phát nhạc nền, và điều khiển được qua tab thông báo của máy.
> Đăng nhập bằng Google cũng cần phải refactor lại để nó gọi qua giao diện của mobile được, tính năng này rất quan trọng đó.
> Cái chọn file thì bạn cũng code lại giúp t luôn nhé.
> Trình đọc màn hình thì hiện giờ chưa cần ưu tiên, có thể để sau.
> Mục tiêu cho project nhỏ này chỉ là một bản ứng dụng siêu nhẹ cho android, nên các bản cho máy khác mình không cần care.

### 1.B — 2026-12-10 (least code change, easy to update from upstream)

> Đề xuất các hướng mà thay đổi code ít nhất có thể mà cũng dễ update sau này

### 1.A — 2026-12-10 (port ytm-rs to mobile; S25+ emulator first)

> Alo bạn ơi, t đang muốn bạn giúp port project ytm rs trên github sang mobile ấy. Bạn check cái project kyara để hiểu cách chạy mobile nhé, t tải hết các thứ cần thiết rồi đó. Chạy trên cái s25+ giả lập trước nhé.

## 2. Reading

| # | Principle | From |
|---|---|---|
| P1 | Android only. Desktop builds may break; no effort spent keeping them. | 1.C |
| P2 | Ultra-light: small release APK, arm64 only for phones, no Gradle. | 1.C |
| P3 | Every desktop feature stays reachable on the phone. A feature that cannot work on Android is listed in `docs/quality-debt.md`, never silently dropped. | 1.C |
| P4 | Phone layout follows researched patterns (Spotify, Material 3); designed and approved before coding. | 1.C |
| P5 | Background playback, controlled from the notification and lock screen. | 1.C |
| P6 | Google sign-in through Android's own UI. | 1.C |
| P7 | Smallest diff to upstream files; Android code lives in `android/`. | 1.B |
| P8 | Screen reader support deferred. | 1.C |
