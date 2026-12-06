---
title: Xuất Markdown sang PDF, Word, HTML và EPUB trong Washi
description: Cách xuất ghi chú Washi sang PDF, Word, HTML, trang chiếu, EPUB, LaTeX, OpenDocument hoặc RTF, in, chia sẻ và sao chép văn bản định dạng sang ứng dụng khác.
nav: Xuất, in, chia sẻ
h1: Xuất, in và chia sẻ
lead: Biến ghi chú thành PDF, tài liệu Word, trang web hoặc sách điện tử, kèm hình ảnh, công thức và sơ đồ.
---

## Xuất {#export}

Chọn Tệp → Xuất, rồi chọn một định dạng. Washi sẽ hỏi nơi lưu tệp.

| Định dạng | Mục menu | Ghi chú |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Dàn trang giống ghi chú, có ngắt trang. |
| Word | Word (.docx)… | Mở được trong Word, Pages, Google Docs và LibreOffice. |
| HTML | HTML… | Một trang web, mở được trong mọi trình duyệt hoặc đưa lên trang web. |
| Trang chiếu | Trang chiếu (PDF)… | Ghi chú dưới dạng bản trình chiếu, mỗi trang một trang chiếu. Xem [Trang chiếu](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Sách điện tử cho Apple Books, Kobo và các trình đọc khác. |
| LaTeX | LaTeX (Pandoc)… | Tệp `.tex` cho LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Tệp `.odt` cho LibreOffice. |
| RTF | RTF (Pandoc)… | Văn bản có định dạng cho các trình xử lý văn bản cũ. |

Mọi bản xuất đều có hình ảnh, công thức toán, sơ đồ Mermaid, bảng, chú thích cuối trang và mục lục `[TOC]`. Liên kết wiki trở thành liên kết thông thường.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument và RTF được tạo bởi [Pandoc](https://pandoc.org), một trình chuyển đổi miễn phí. Lần đầu bạn chọn một trong các định dạng này, Washi đề nghị tải Pandoc xuống, khoảng 40 MB, và giữ lại để dùng sau. Bạn cũng có thể tải trước trong Cài đặt → Tệp → Pandoc.

PDF, Word, HTML và trang chiếu không cần Pandoc.

## In {#print}

Tệp → In dàn trang ghi chú giống như khi xuất PDF.

- **macOS** hiện hộp thoại in quen thuộc, nơi bạn cũng có thể lưu thành PDF.
- **Windows và Linux** mở PDF trong trình xem PDF của hệ thống; hãy in từ đó.

## Chia sẻ {#share}

Trên Mac, Tệp → Chia sẻ gửi ghi chú qua menu chia sẻ của hệ thống: Mail, Tin nhắn, AirDrop, Ghi chú và các ứng dụng khác.

## Sao chép và dán {#copy-and-paste}

- Sao chép văn bản từ Washi cho các ứng dụng khác văn bản đã định dạng: chữ đậm vẫn đậm trong Mail, Word hay Google Docs.
- Dán từ Word, Google Docs, Pages hoặc trang web cho ra Markdown gọn gàng, không kèm phông chữ và màu của trang.
- <kbd>cmd-shift-v</kbd> dán dưới dạng văn bản thuần.

## Trên điện thoại và máy tính bảng {#on-the-phone-and-tablet}

Nút chia sẻ trong ghi chú có các lựa chọn **Chia sẻ tệp Markdown**, **Xuất dạng PDF**, **Xuất dạng Word** và **Xuất dạng HTML**.
