---
title: Cài đặt Washi: giải thích mọi tùy chọn kèm ví dụ
description: Mọi cài đặt của Washi, giá trị mặc định và tác dụng: chủ đề, phông chữ, cỡ chữ, độ rộng cột, hỗ trợ khi gõ, dấu ngoặc kép, trang chiếu, trợ lý và tệp.
nav: Cài đặt
h1: Cài đặt
lead: Mọi tùy chọn trong Cài đặt của Washi, giá trị ban đầu của nó và tác dụng của nó.
---

Mở Cài đặt bằng <kbd>cmd-,</kbd>, hoặc từ menu Washi trên Mac và menu ☰ trên Windows và Linux. Thay đổi có hiệu lực ngay; không có nút Lưu. Cài đặt có hai trang: **Cài đặt chung**, được mô tả ở đây, và **Phím tắt**, được mô tả trong [Phím tắt](/docs/shortcuts/#change-a-shortcut).

## Giao diện {#appearance}

| Cài đặt | Mặc định | Tác dụng |
|---|---|---|
| Chủ đề | Hệ thống | **Hệ thống** theo chế độ sáng hoặc tối của máy tính. **Sáng** và **Tối** cố định một chế độ. Chủ đề tùy chỉnh từ thư mục themes cũng hiện ở đây. |
| Ngôn ngữ | Hệ thống | Ngôn ngữ của menu và thông báo. Washi có 34 ngôn ngữ. |

<kbd>cmd-shift-l</kbd> chuyển giữa sáng và tối bất cứ lúc nào. Để tạo chủ đề của riêng bạn, xem [Chủ đề tùy chỉnh](/docs/views/#custom-themes).

## Văn bản {#text}

| Cài đặt | Mặc định | Tác dụng |
|---|---|---|
| Phông chữ văn bản | Hệ thống | Phông chữ cho văn bản của ghi chú. Bất kỳ phông nào đã cài trên máy tính. |
| Phông chữ mã | Phông đơn cách của hệ thống | Phông chữ cho khối mã, mã nội dòng và chế độ mã nguồn. |
| Cỡ chữ | 16 | Cỡ chữ tính bằng point ở mức thu phóng 100%, từ 10 đến 32. |
| Độ rộng cột | 48 | Độ rộng cột văn bản tính bằng em, từ 30 đến 120. Một em chứa khoảng hai ký tự, nên 48 vừa khoảng 96 ký tự trên một dòng. |

Ví dụ: với Cỡ chữ 18 và Độ rộng cột 40, chữ to hơn và dòng ngắn hơn, dễ đọc hơn trên màn hình lớn. Thu phóng (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) tạm thời đổi kích thước ghi chú mà không thay đổi các cài đặt này.

## Nhập liệu {#typing}

| Cài đặt | Mặc định | Tác dụng | Ví dụ |
|---|---|---|---|
| Số dòng trong khối mã | Tắt | Đánh số dòng cho mọi khối mã. | |
| Chỉ số trên ^x^ | Bật | Văn bản giữa hai dấu mũ được vẽ nâng lên. Khi xuất được ghi thành `<sup>`. | `x^2^` → x² |
| Chỉ số dưới ~x~ | Tắt | Văn bản giữa hai dấu ngã đơn được vẽ hạ xuống. Ban đầu tắt vì GitHub hiểu một dấu `~` đơn lẻ là gạch ngang. | `H~2~O` → H₂O |
| Tự đóng ngoặc và dấu ngoặc kép | Bật | Gõ dấu ngoặc mở hoặc dấu ngoặc kép sẽ thêm phần đóng. Khi đang chọn văn bản, văn bản được bao lại, còn `*`, `` ` `` và `~` định dạng nó. | `(` → `()` |
| Dấu câu thông minh | Bật | Đổi ký hiệu kiểu máy đánh chữ thành ký hiệu typographic. Không bao giờ áp dụng trong mã. | `--` → —, `...` → …, `it's` → it’s |
| Dấu ngoặc kép | Theo ngôn ngữ | Dấu ngoặc kép mà dấu câu thông minh sẽ gõ. | xem bên dưới |
| Mã viết tắt emoji | Bật | Đổi mã nằm giữa hai dấu hai chấm thành emoji, và hiện danh sách khi bạn gõ. | `:tada:` → 🎉 |
| Kiểm tra chính tả | Bật | Gạch dưới từ sai chính tả bằng chấm đỏ. Bấm chuột phải vào từ để xem gợi ý, **Tìm hiểu chính tả** hoặc **Bỏ qua chính tả**. | |

### Dấu ngoặc kép {#quotes}

| Lựa chọn | Gõ `"quote"` cho ra |
|---|---|
| Theo ngôn ngữ | dấu của ngôn ngữ Washi, theo danh sách bên dưới |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Thẳng | "quote", không đổi |

**Theo ngôn ngữ** theo ngôn ngữ của menu Washi (Cài đặt → Ngôn ngữ), không theo ngôn ngữ của ghi chú. Tiếng Nga, Ukraina, Pháp, Tây Ban Nha, Ý, Bồ Đào Nha, Catalan, Hy Lạp, Na Uy, Ả Rập, Ba Tư và tiếng Việt dùng « ». Tiếng Đức, Séc, Slovakia, Ba Lan, Romania, Croatia, Hungary, Đan Mạch, Bulgaria và Litva dùng „ “. Mọi ngôn ngữ khác dùng “ ”.

### Từ điển chính tả {#spelling-dictionaries}

- **macOS** dùng từ điển của chính máy Mac. Các từ bạn thêm được dùng chung với những ứng dụng Mac khác.
- **Windows** dùng trình kiểm tra chính tả của chính Windows, cho các ngôn ngữ đã thêm trong Cài đặt của Windows.
- **Linux** dùng từ điển Hunspell từ `/usr/share/hunspell` và các thư mục tương tự. Hãy cài từ điển cho ngôn ngữ của bạn, ví dụ `sudo apt install hunspell-de-de` hoặc `sudo dnf install hunspell-de`.

Mỗi hệ chữ viết được kiểm tra theo ngôn ngữ riêng của nó, nên tiếng Nga và tiếng Anh trong cùng một ghi chú đều được kiểm tra.

## Trang chiếu {#slides}

Giá trị mặc định cho mọi buổi trình chiếu. Cài đặt riêng của bản trình chiếu trong front matter được ưu tiên. Xem [Trang chiếu](/docs/slides/).

| Cài đặt | Mặc định | Tác dụng |
|---|---|---|
| Chủ đề | Cổ điển | **Cổ điển**, **Ấm áp (Gaia)** hoặc **Căn giữa (Uncover)**: ba chủ đề của Marp. |
| Trang chiếu tối | Tắt | Chữ sáng trên trang chiếu tối. Khi đó trang chiếu có lớp `invert` sẽ là trang sáng. |
| Kích thước | 16:9 | 16:9 hoặc 4:3. |
| Phông chữ trang chiếu | Giống văn bản | Phông chữ chỉ dùng cho trang chiếu. |
| Số trang chiếu | Bật | Số ở góc mỗi trang chiếu. |
| Đầu trang | trống | Văn bản ở đầu mọi trang chiếu. `{title}` được thay bằng tên ghi chú. |
| Chân trang | trống | Văn bản ở cuối mọi trang chiếu, với `{title}` như ở đầu trang. |

Ví dụ: Chân trang `{title} · ACME` trong ghi chú tên `Q4 review.md` sẽ hiện “Q4 review · ACME” trên mọi trang chiếu.

## Trợ lý {#assistant}

| Cài đặt | Mặc định | Tác dụng |
|---|---|---|
| Trợ lý | Tự động | Công cụ AI sẽ dùng: Claude Code, Codex, Gemini CLI hoặc Ollama. **Tự động** chọn công cụ đầu tiên tìm thấy trên máy tính. |
| Mô hình cho … | trống | Tên mô hình cho công cụ đó. Để trống thì dùng mô hình mặc định của công cụ. |

Văn bản của bạn chỉ được gửi đến công cụ bạn chọn. Xem [Trợ lý](/docs/assistant/).

## Tệp {#files}

| Cài đặt | Tác dụng |
|---|---|
| Tệp Markdown | Cho biết Washi có mở tệp `.md` khi bấm đúp hay không, kèm nút để đặt Washi làm ứng dụng mặc định. Chỉ hiện trên những hệ thống mà Washi kiểm tra được điều này. |
| Pandoc | Cho biết Pandoc đã được cài chưa, kèm nút để tải xuống. Chỉ cần Pandoc để xuất EPUB, LaTeX, OpenDocument và RTF. |

## Thư mục dữ liệu {#data-folder}

Cài đặt, phím tắt, chủ đề tùy chỉnh và các tab chưa lưu được giữ trong một thư mục:

| Hệ thống | Thư mục |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Bên trong có:

- `settings.json`: các cài đặt trên trang này.
- `keymap.json`: phím tắt của riêng bạn. Xem [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: chủ đề tùy chỉnh.

Để bắt đầu lại với cài đặt mặc định, hãy thoát Washi và xóa `settings.json`. Nếu không đọc được tệp, Washi khởi động với giá trị mặc định và giữ tệp hỏng dưới tên `settings.json.bad`.

### settings.json {#settingsjson}

Có thể sửa tệp bằng tay khi Washi đang đóng. Mọi khóa đều không bắt buộc:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` hoặc tên một chủ đề tùy chỉnh.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` hoặc `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` nghĩa là để hệ thống chọn hoặc Tự động.
- `offer_default_app`: `false` ẩn thanh đề nghị mở tệp Markdown bằng Washi.

### Cài đặt riêng để thử nghiệm {#separate-settings-for-testing}

Đặt biến môi trường `WASHI_SESSION_DIR` thành một thư mục khác để chạy Washi với cài đặt và tab chưa lưu riêng, ví dụ để thử bản dựng mới mà không ảnh hưởng tới cài đặt của bạn:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
