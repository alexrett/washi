---
title: Tạo trang chiếu từ Markdown trong Washi
description: Trình chiếu bất kỳ ghi chú Washi nào: ngắt trang chiếu, bố cục, chủ đề, hình ảnh, cột và ghi chú người trình bày theo cú pháp Marp, và xuất sang PDF.
nav: Trang chiếu
h1: Trang chiếu
lead: Ghi chú nào cũng có thể trình chiếu. Viết bằng Markdown, nhấn một phím và bắt đầu thuyết trình.
---

## Trình chiếu một ghi chú {#play-a-note-as-slides}

Xem → Trình chiếu (<kbd>cmd-alt-p</kbd>). Trong khi trình chiếu:

| Phím | Thao tác |
|---|---|
| <kbd>right</kbd> hoặc <kbd>space</kbd> | Trang chiếu tiếp theo |
| <kbd>left</kbd> | Trang chiếu trước |
| <kbd>n</kbd> | Hiện hoặc ẩn ghi chú người trình bày |
| <kbd>escape</kbd> | Kết thúc trình chiếu |

Tệp → Xuất → Trang chiếu (PDF) lưu bản trình chiếu thành PDF, mỗi trang một trang chiếu.

## Trang chiếu bắt đầu ở đâu {#where-slides-start}

- `---` trên một dòng riêng bắt đầu một trang chiếu mới.
- Ghi chú không có `---` nào sẽ có một trang chiếu cho mỗi tiêu đề `#` và `##`, nên một ghi chú bình thường vẫn trình chiếu được ngay.
- Văn bản không vừa trang chiếu sẽ được thu nhỏ.

```markdown
# Tổng kết quý 4

Doanh số và kế hoạch

---

## Những điều đã làm tốt

- Hai thị trường mới
- Tỷ lệ rời bỏ giảm còn 2%
```

## Bắt đầu từ mẫu {#start-from-a-template}

- Tệp → **Bản trình chiếu mới** mở một bản trình chiếu thể hiện mọi bố cục. Hãy sửa văn bản và giữ lại những gì bạn cần.
- Định dạng → **Trang chiếu** chèn một bố cục tại con trỏ: Trang tiêu đề, Gạch đầu dòng, Hai cột, Ảnh bên trái, Ảnh bên phải, Phân đoạn hoặc Ghi chú người trình bày.
- Tác vụ **Thành trang chiếu** của [trợ lý](/docs/assistant/) biến một ghi chú hoặc vùng chọn thành bản trình chiếu.

## Chỉ thị {#directives}

Trang chiếu dùng cú pháp của [Marp](https://marp.app). Cài đặt cho cả bản trình chiếu nằm trong front matter ở đầu ghi chú:

```markdown
---
theme: gaia
paginate: true
footer: Tổng kết quý 4
---
```

| Chỉ thị | Giá trị | Tác dụng |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Giao diện của bản trình chiếu |
| `paginate` | `true`, `false` | Số trang chiếu |
| `size` | `16:9`, `4:3` | Tỷ lệ khung của trang chiếu |
| `header`, `footer` | văn bản bất kỳ | Văn bản trên mọi trang chiếu |
| `headingDivider` | `1` đến `6` | Bắt đầu trang chiếu mới ở mỗi tiêu đề cấp này hoặc cao hơn |
| `backgroundColor`, `color` | một màu CSS | Màu của trang chiếu và văn bản |
| `class` | `lead`, `invert`, `columns` | Bố cục cho trang chiếu |

## Bố cục {#layouts}

Một lớp (class) thay đổi bố cục của một trang chiếu. Hãy đặt nó trong một chú thích HTML trên trang chiếu:

```markdown
<!-- _class: lead -->
# Cảm ơn!
```

- `lead` căn giữa trang chiếu: hợp cho tiêu đề và phân đoạn.
- `invert` đảo sáng và tối.
- `columns` đặt mỗi tiêu đề phụ hoặc khối vào một cột riêng.

`<!-- _class: … -->` có dấu gạch dưới chỉ áp dụng cho trang chiếu này. `<!-- class: … -->` không có dấu gạch dưới áp dụng cho trang chiếu này và mọi trang chiếu sau đó.

## Hình ảnh {#pictures}

| Bạn viết | Bạn nhận được |
|---|---|
| `![bg](photo.jpg)` | Ảnh phủ kín trang chiếu, nằm sau văn bản |
| `![bg contain](photo.jpg)` | Toàn bộ ảnh vừa trong trang chiếu |
| `![bg left:40%](photo.jpg)` | Ảnh phủ 40% bên trái, văn bản nằm bên phải |
| `![bg right](photo.jpg)` | Ảnh ở nửa bên phải |
| `![bg vertical](a.jpg)` | Nhiều ảnh nền xếp từ trên xuống dưới thay vì cạnh nhau |
| `![w:300](chart.png)` | Ảnh rộng 300 pixel |

## Ghi chú người trình bày {#speaker-notes}

Mọi chú thích HTML khác đều là ghi chú người trình bày. Ghi chú không hiện trên trang chiếu; nhấn <kbd>n</kbd> khi trình chiếu để đọc.

```markdown
## Giá

- Miễn phí trên mọi nền tảng

<!-- Nhắc khán giả rằng đây là mã nguồn mở. -->
```

## Mặc định cho mọi bản trình chiếu {#defaults-for-every-deck}

Cài đặt → Trang chiếu đặt chủ đề, trang chiếu tối, kích thước, phông chữ, số trang chiếu, đầu trang và chân trang cho những bản trình chiếu không tự đặt. `{title}` trong đầu trang hoặc chân trang được thay bằng tên ghi chú. Xem [Cài đặt](/docs/settings/#slides).
