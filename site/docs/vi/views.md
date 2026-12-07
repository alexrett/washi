---
title: Chế độ xem Washi: mã nguồn, tập trung, máy đánh chữ
description: Cách chế độ mã nguồn, chế độ tập trung, chế độ máy đánh chữ, thanh bên, thu phóng và thanh trạng thái hoạt động trong Washi, và cách tạo chủ đề màu riêng.
nav: Chế độ xem và chủ đề
h1: Chế độ xem và chủ đề
lead: Những cách nhìn một ghi chú: đã định dạng hay ở dạng thô, có đủ mọi thứ xung quanh hay không có gì cả, sáng hay tối.
---

## Cửa sổ {#the-window}

- **Tab** dọc phía trên: mỗi ghi chú đang mở một tab.
- **Thanh bên** ở bên trái, với ba tab: **Tệp** (<kbd>cmd-shift-1</kbd>), **Dàn ý** (<kbd>cmd-shift-2</kbd>) và **Tìm kiếm** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> hiện hoặc ẩn thanh bên. Kéo mép của nó để đổi độ rộng.
- **Ghi chú** ở giữa, trong một cột rộng bằng cài đặt [Độ rộng cột](/docs/settings/#text).
- **Thanh trạng thái** ở dưới cùng: ghi chú đã lưu hay chưa, số từ, ký tự, câu và thời gian đọc, cùng các nút cho chế độ mã nguồn, chế độ máy đánh chữ, chủ đề và trợ lý.
- **Trợ lý** ở bên phải, khi được mở (<kbd>cmd-shift-a</kbd>).

## Chế độ mã nguồn {#source-mode}

<kbd>cmd-/</kbd> hiển thị ghi chú dưới dạng Markdown thô, thấy rõ mọi dấu `#`, `*` và `|`. Nhấn lần nữa để trở về chế độ xem định dạng. Thanh trạng thái ghi **mã nguồn** khi chế độ này đang bật.

Chế độ mã nguồn áp dụng riêng cho từng tab: các ghi chú khác vẫn ở dạng định dạng. Phím tắt định dạng và menu Định dạng chỉ hoạt động trong chế độ xem định dạng.

Các tệp không phải Markdown, như HTML, JSON hay mã nguồn, luôn mở ở chế độ mã nguồn. Washi không bao giờ ghi lại chúng thành Markdown.

## Chế độ máy đánh chữ {#typewriter-mode}

<kbd>f9</kbd> bật và tắt chế độ máy đánh chữ. Chế độ này cũng có trong Xem → Chế độ máy đánh chữ và trên một nút ở thanh trạng thái.

Trong chế độ máy đánh chữ:

- dòng bạn đang gõ luôn nằm giữa cửa sổ, như trên máy đánh chữ;
- tab, thanh bên, thanh trạng thái và trợ lý bị ẩn, chỉ còn lại văn bản.

> **Để lấy lại mọi thứ, hãy nhấn Esc** (hoặc nhấn F9 lần nữa). Bạn cũng có thể bấm vào nút mờ ở góc trên bên phải cửa sổ, hoặc bấm chuột phải vào trang và chọn **Thoát chế độ máy đánh chữ**.

## Chế độ tập trung {#focus-mode}

<kbd>f8</kbd> làm mờ mọi đoạn văn trừ đoạn bạn đang viết. Nhấn lần nữa để phần còn lại hiện trở lại. Chế độ này cũng có trong Xem → Chế độ tập trung.

Chế độ tập trung và chế độ máy đánh chữ dùng chung được: bật cả hai để có một trang chỉ với một đoạn văn sáng ở giữa và không gì khác.

## Thu phóng {#zoom}

| Thao tác | Phím tắt |
|---|---|
| Phóng to | <kbd>cmd-=</kbd> |
| Thu nhỏ | <kbd>cmd--</kbd> |
| Kích thước thực | <kbd>cmd-0</kbd> |

Thu phóng chỉ thay đổi ghi chú: tab và thanh bên giữ nguyên kích thước. Để thay đổi lâu dài, hãy đặt [Cỡ chữ](/docs/settings/#text).

## Sáng và tối {#light-and-dark}

<kbd>cmd-shift-l</kbd>, hoặc nút mặt trời và mặt trăng trên thanh trạng thái, chuyển giữa chủ đề sáng và tối. Để theo hệ thống, hoặc luôn dùng một chủ đề, hãy chọn trong Cài đặt → Chủ đề.

## Chủ đề tùy chỉnh {#custom-themes}

Chủ đề là một tệp JSON trong thư mục `themes` của [thư mục dữ liệu](/docs/settings/#data-folder). Washi đọc thư mục này trong khi chạy: lưu một tệp vào đó và các chủ đề của nó sẽ hiện trong Cài đặt → Chủ đề.

Hãy bắt đầu từ ví dụ trong mã nguồn, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Mỗi tệp chứa một nhóm chủ đề:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` là `light` hoặc `dark`.
- `colors` nhận màu dạng hex; màu tám chữ số như `#C2410C33` sẽ trong suốt một phần.
- Màu bạn bỏ qua sẽ lấy màu mặc định của chế độ đó.
- Tệp ví dụ liệt kê mọi tên màu, từ `title_bar.background` đến `primary.background`.

## Chính tả {#spelling}

Từ sai chính tả có chấm đỏ. Bấm chuột phải vào từ để xem gợi ý, **Học chính tả** hoặc **Bỏ qua chính tả**. Để tắt, dùng Cài đặt → [Kiểm tra chính tả](/docs/settings/#typing).
