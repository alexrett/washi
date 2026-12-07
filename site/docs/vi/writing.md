---
title: Viết Markdown trong Washi: cú pháp kèm ví dụ
description: Gõ gì trong Washi để có tiêu đề, danh sách, việc cần làm, bảng, mã, công thức, sơ đồ, liên kết, liên kết wiki, hình ảnh, chú thích và hộp cảnh báo.
nav: Viết bằng Markdown
h1: Viết bằng Markdown
lead: Gõ Markdown và Washi định dạng ngay khi bạn viết. Tệp vẫn giữ Markdown, nên mọi ứng dụng khác đều đọc được.
---

## Cách hoạt động {#how-it-works}

Washi không có khung xem trước riêng. Khi bạn gõ `## ` ở đầu dòng, dòng đó lập tức thành tiêu đề. Khi bạn đóng `**bold**`, dấu sao biến mất và từ đó thành chữ đậm. Chỉ cần một lần <kbd>cmd-z</kbd> là văn bản gốc trở lại, nếu bạn muốn giữ dấu sao.

Bạn cũng có thể định dạng bằng phím tắt và menu Định dạng mà không cần gõ Markdown. Để xem và sửa Markdown thô, nhấn <kbd>cmd-/</kbd> để vào [chế độ mã nguồn](/docs/views/#source-mode).

## Văn bản {#text}

| Bạn gõ | Bạn nhận được | Hoặc nhấn |
|---|---|---|
| `**bold**` | **đậm** | <kbd>cmd-b</kbd> |
| `*italic*` | *nghiêng* | <kbd>cmd-i</kbd> |
| `~~struck~~` | gạch ngang | <kbd>cmd-shift-x</kbd> |
| một dấu backtick ở mỗi bên | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | tô sáng | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (chỉ số trên) | |
| `H~2~O` | H₂O (chỉ số dưới, khi được bật trong Cài đặt) | |
| `[Washi](https://washi.malikov.tech)` | một liên kết | <kbd>cmd-k</kbd> |

Khi đang chọn văn bản, gõ `*`, `` ` `` hoặc `~` sẽ bao vùng chọn bằng ký hiệu đó. Dấu ngoặc và dấu ngoặc kép cũng bao vùng chọn.

<kbd>shift-enter</kbd> xuống dòng mới trong cùng một đoạn văn.

## Tiêu đề {#headings}

Gõ từ một đến sáu dấu `#` và một dấu cách ở đầu dòng:

```markdown
# Tiêu đề 1
## Tiêu đề 2
### Tiêu đề 3
```

Hoặc nhấn từ <kbd>cmd-1</kbd> đến <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> biến tiêu đề trở lại thành văn bản thường. Tiêu đề hiện trong Dàn ý ở thanh bên (<kbd>cmd-shift-2</kbd>); bấm vào một tiêu đề để nhảy tới đó.

## Danh sách và việc cần làm {#lists-and-tasks}

| Bạn gõ ở đầu dòng | Bạn nhận được |
|---|---|
| `- ` hoặc `* ` hoặc `+ ` | danh sách dấu đầu dòng |
| `1. ` | danh sách đánh số |
| `[ ] ` hoặc `- [ ] ` | việc cần làm chưa đánh dấu |
| `[x] ` | việc cần làm đã đánh dấu |
| `> ` | trích dẫn |
| `---` và <kbd>enter</kbd> | đường kẻ ngang |

- <kbd>tab</kbd> thụt lề một mục danh sách, <kbd>shift-tab</kbd> đưa nó ra lại.
- <kbd>enter</kbd> trên một mục trống sẽ kết thúc danh sách.
- Bấm vào ô đánh dấu để đánh dấu.
- Phím tắt trong menu Định dạng: danh sách dấu đầu dòng <kbd>cmd-alt-u</kbd>, danh sách đánh số <kbd>cmd-alt-o</kbd>, danh sách công việc <kbd>cmd-alt-x</kbd>, trích dẫn <kbd>cmd-alt-q</kbd>.

## Hộp cảnh báo {#alerts}

Hộp cảnh báo kiểu GitHub là trích dẫn có nhãn ở dòng đầu tiên:

```markdown
> [!TIP]
> Nhấn Esc để thoát chế độ máy đánh chữ.
```

Các nhãn là `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` và `[!CAUTION]`. Mỗi loại có một màu riêng.

## Bảng {#tables}

Gõ một hàng tiêu đề rồi nhấn <kbd>enter</kbd>:

```markdown
| Tên | Giá |
```

Washi tạo một bảng với hàng tiêu đề đó và một hàng trống. Hoặc chèn bảng bằng <kbd>cmd-alt-t</kbd>. Sau đó:

- <kbd>tab</kbd> và <kbd>shift-tab</kbd> di chuyển giữa các ô. <kbd>tab</kbd> ở ô cuối cùng sẽ thêm một hàng.
- <kbd>cmd-alt-up</kbd> và <kbd>cmd-alt-down</kbd> chèn một hàng bên trên hoặc bên dưới.
- <kbd>cmd-alt-left</kbd> và <kbd>cmd-alt-right</kbd> chèn một cột bên trái hoặc bên phải.
- <kbd>cmd-alt-backspace</kbd> xóa hàng hoặc cột.
- Tay nắm cạnh một hàng hoặc phía trên một cột mở ra menu: chèn, xóa và căn chỉnh cột.
- <kbd>cmd-enter</kbd> rời bảng, sang dòng ngay sau nó.

Ô sao chép từ Excel, Numbers hoặc Google Sheets được dán thành bảng.

## Mã {#code}

Gõ ba dấu backtick và tên ngôn ngữ, rồi nhấn <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Hoặc nhấn <kbd>cmd-alt-c</kbd>. Mã được tô màu theo ngôn ngữ của nó. Khi con trỏ nằm trong khối mã, một nút ngôn ngữ hiện ở góc khối. Có thể bật số dòng trong [Cài đặt](/docs/settings/#typing).

Để rời khối mã, nhấn <kbd>enter</kbd> trên dòng cuối trống của khối, hoặc phím mũi tên xuống ở cuối ghi chú.

## Công thức toán {#math}

Công thức dùng cú pháp LaTeX, được vẽ bằng KaTeX:

```markdown
Trong dòng: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> chèn một khối công thức toán. Công thức hóa học dùng `\ce{…}`, ví dụ `$\ce{H2O}$`.

## Sơ đồ {#diagrams}

Khối mã Mermaid được vẽ thành sơ đồ:

````markdown
```mermaid
graph LR
  Ý_tưởng --> Bản_nháp --> Xong
```
````

Lưu đồ, sơ đồ tuần tự, biểu đồ Gantt, biểu đồ tròn và các loại Mermaid khác đều dùng được.

## Liên kết {#links}

- Chọn văn bản và nhấn <kbd>cmd-k</kbd> để thêm liên kết. Khi con trỏ nằm trong liên kết, một bảng nhỏ hiện địa chỉ của nó; <kbd>cmd-k</kbd> mở bảng đó để sửa.
- <kbd>cmd|ctrl</kbd>-bấm vào liên kết, hoặc đặt con trỏ vào liên kết rồi nhấn <kbd>cmd-enter</kbd>, để mở liên kết.
- Liên kết tới ghi chú khác tính từ vị trí ghi chú hiện tại: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` mở ghi chú ngay tại tiêu đề đó. `[Ideas](ideas)` tìm tới `ideas.md`.
- `[Up](#top)` nhảy tới một tiêu đề trong cùng ghi chú.
- Liên kết tới các tệp khác sẽ mở chúng bằng ứng dụng tương ứng.

### Liên kết wiki {#wiki-links}

Viết tên ghi chú trong cặp ngoặc vuông kép để liên kết tới nó, ở bất kỳ đâu trong thư mục:

```markdown
Xem [[Plan]], [[Plan#Step 2]] hoặc [[Plan|kế hoạch]].
```

Gõ `[[` sẽ hiện danh sách ghi chú trong thư mục. Nếu chưa có ghi chú nào mang tên đó, mở liên kết sẽ tạo ghi chú mới. Khi xuất, liên kết wiki trở thành liên kết thông thường.

## Hình ảnh {#pictures}

```markdown
![Con mèo trên bàn phím](assets/cat.jpg)
```

- Thả một hình ảnh vào ghi chú: ảnh được sao chép vào thư mục `assets` cạnh ghi chú và được liên kết.
- Hoặc chọn Định dạng → Ảnh… để chọn một ảnh: ảnh được chèn tại con trỏ và sao chép vào `assets` theo cách tương tự.
- Bấm vào hình ảnh để đặt kích thước (Gốc, hoặc từ 25 đến 100% độ rộng cột) và mô tả của nó.
- Hình ảnh từ web có thể được lưu vào `assets` bằng **Lưu vào assets**, để ghi chú dùng được khi ngoại tuyến.

## Chú thích cuối trang và mục lục {#footnotes-and-contents}

```markdown
Washi lưu tệp thuần.[^1]

[^1]: Nói chính xác là Markdown.
```

Một dòng chứa `[TOC]` hiển thị mục lục được tạo từ các tiêu đề.

## HTML {#html}

HTML mà các tệp README dùng được hiển thị như trên GitHub: `<p align="center">`, `<img width="200">`, `<details>` và `<summary>`, `<kbd>`, `<b>`, `<br>`, liên kết và bảng. `<video>`, `<audio>` và `<iframe>` hiển thị dưới dạng thẻ, bấm vào để mở. Bấm vào một khối HTML để sửa mã nguồn của nó.

## Hỗ trợ khi gõ {#typing-help}

Có thể tắt từng tính năng này trong [Cài đặt](/docs/settings/#typing).

| Tính năng | Ví dụ |
|---|---|
| Tự đóng ngoặc và dấu ngoặc kép | `(` thêm `)`; `"` thêm dấu ngoặc kép đóng |
| Dấu câu thông minh | `--` thành —, `...` thành …, `"text"` thành “text” |
| Mã viết tắt emoji | `:smile:` thành 😄; gõ `:sm` sẽ hiện danh sách |
| Chính tả | từ sai chính tả có chấm đỏ; bấm chuột phải để xem gợi ý |

Dấu câu thông minh không bao giờ thay đổi văn bản bên trong mã.

## Menu chuột phải {#right-click-menu}

Bấm chuột phải ở bất kỳ đâu trên trang để có các lệnh bạn cần khi viết:

- trên một từ sai chính tả, gợi ý chính tả hiện trước, sau đó là **Học chính tả** và **Bỏ qua chính tả**;
- Cắt, Sao chép, Dán và Dán dưới dạng văn bản thuần;
- **Định dạng**: đậm, nghiêng, gạch ngang, tô sáng, mã nội dòng và liên kết;
- **Kiểu đoạn văn**: văn bản thường, tiêu đề 1 đến 6, trích dẫn và danh sách;
- **Chèn**: bảng, ảnh, khối mã, khối công thức toán và đường kẻ ngang;
- **Bảng**, khi ở trong bảng: thêm hàng và cột, hoặc xóa hàng hay cột tại con trỏ.

Bấm chuột phải không di chuyển con trỏ: lệnh áp dụng cho vùng chọn, hoặc chèn tại con trỏ.

## Dán {#pasting}

- Văn bản sao chép từ Word, Google Docs, Pages hoặc trang web được dán thành Markdown gọn gàng.
- <kbd>cmd-shift-v</kbd> dán dưới dạng văn bản thuần, không có định dạng.
- Khi sao chép từ Washi, các ứng dụng khác nhận được văn bản đã định dạng.
