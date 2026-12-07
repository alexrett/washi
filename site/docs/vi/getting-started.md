---
title: Bắt đầu với Washi: cài đặt, mở, viết, lưu
description: Cài Washi trên Mac, Windows hoặc Linux, mở thư mục ghi chú Markdown, viết ghi chú đầu tiên và tìm hiểu cách lưu, tab và Mở nhanh hoạt động.
nav: Bắt đầu
h1: Bắt đầu
lead: Cài Washi, mở một thư mục ghi chú và viết ghi chú đầu tiên chỉ trong vài phút.
---

## Cài đặt {#install}

| Hệ thống | Cách làm |
|---|---|
| macOS 13 trở lên | Tải tệp DMG về, hoặc chạy `brew install --cask alexrett/tap/washi`. Xem [Washi cho Mac](/mac/). |
| Windows 10 trở lên, 64-bit | Cài đặt từ [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), chạy trình cài đặt, hoặc tệp `washi.exe` di động. Xem [Washi cho Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 trở lên) | Cài gói `.deb` hoặc `.rpm`, hoặc giải nén tệp lưu trữ. Xem [Washi cho Linux](/linux/). |
| iPhone và iPad, iOS 17 trở lên | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 trở lên | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi miễn phí trên mọi nền tảng. Không tài khoản, không quảng cáo, không theo dõi.

## Mở ghi chú của bạn {#open-your-notes}

Washi làm việc với các tệp đã có sẵn trên ổ đĩa. Không có thư viện nào để nhập vào.

- **Một thư mục.** Tệp → Mở thư mục (<kbd>cmd-shift-o</kbd>) hiển thị thư mục trong thanh bên. Bấm vào một ghi chú để mở.
- **Một tệp riêng lẻ.** Tệp → Mở (<kbd>cmd-o</kbd>), hoặc kéo tệp vào cửa sổ.
- **Tệp hoặc thư mục gần đây.** Tệp → Mở mục gần đây.
- **Từ terminal trên Mac.** `open -a Washi notes.md folder/` mở các tệp thành tab và thư mục trong thanh bên.

Để Washi mở tệp `.md` khi bấm đúp, hãy bấm **Đặt làm mặc định** trên thanh hỏi “Mở tệp Markdown bằng Washi theo mặc định?”, hoặc dùng Cài đặt → Tệp → Tệp Markdown. **Để sau** ẩn thanh này vĩnh viễn; nút trong Cài đặt vẫn còn.

## Viết {#write}

Nhấn <kbd>cmd-n</kbd> để mở tab mới và bắt đầu gõ. Markdown biến thành định dạng ngay khi bạn gõ:

```markdown
# Danh sách mua sắm

- [ ] Bánh mì
- [x] Sữa **tươi**
```

Ở đây `# ` thành tiêu đề, `- [ ] ` thành ô đánh dấu và `**tươi**` thành chữ đậm. Tệp vẫn giữ Markdown, nên mọi trình soạn thảo khác đều đọc được. Xem [Viết bằng Markdown](/docs/writing/) để biết mọi thứ bạn có thể gõ.

## Lưu {#save}

- <kbd>cmd-s</kbd> để lưu. Lần đầu, Washi hỏi tên và thư mục.
- <kbd>cmd-shift-s</kbd> lưu một bản sao với tên khác.
- Thanh trạng thái ghi **đã sửa** khi ghi chú có thay đổi chưa lưu, và **đã lưu** khi ghi chú đã nằm trên ổ đĩa.

Bạn không thể mất văn bản chưa lưu khi thoát ứng dụng. Các tab chưa lưu được giữ lại và trở lại ở lần mở sau, kể cả sau khi ứng dụng gặp sự cố.

Khi lưu, Washi chỉ ghi lại những phần bạn đã thay đổi. Các khối bạn không sửa được giữ nguyên từng byte, nên tệp viết bằng trình soạn thảo khác vẫn giữ phong cách của nó.

Nếu một ghi chú thay đổi trên ổ đĩa trong khi nó có sửa đổi chưa lưu trong Washi, một thanh sẽ hỏi bạn giữ phiên bản nào: **Tải từ ổ đĩa** hoặc **Giữ phiên bản của tôi**.

## Tìm ghi chú {#find-a-note}

- **Mở nhanh** (<kbd>cmd-p</kbd>): gõ một phần tên ghi chú rồi nhấn <kbd>enter</kbd>.
- **Tìm trong thư mục** (<kbd>cmd-shift-f</kbd>): tìm văn bản trong mọi ghi chú của thư mục ở thanh bên.
- **Tìm trong ghi chú** (<kbd>cmd-f</kbd>): tô sáng mọi kết quả khớp ngay khi bạn gõ.

## Tab {#tabs}

- Mỗi ghi chú mở trong một tab riêng. <kbd>cmd-w</kbd> đóng tab đó.
- <kbd>ctrl-tab</kbd> và <kbd>ctrl-shift-tab</kbd>, hoặc <kbd>cmd-shift-]</kbd> và <kbd>cmd-shift-[</kbd>, để chuyển giữa các tab.
- Bấm chuột phải vào một tab, hoặc dùng menu Cửa sổ, để đóng các tab khác, các tab bên phải hoặc bên trái, hoặc tất cả tab.

## Tiếp theo {#next}

- [Phím tắt](/docs/shortcuts/)
- [Cài đặt](/docs/settings/)
- [Hỏi và đáp](/docs/faq/)
