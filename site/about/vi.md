---
title: Về Washi: trình soạn Markdown miễn phí cho mọi thiết bị
description: Vì sao có Washi, Washi cam kết điều gì, được xây dựng bằng Rust trên GPUI ra sao và sắp tới có gì. Miễn phí trên năm nền tảng, mã nguồn mở, không theo dõi.
nav: Giới thiệu
h1: Giới thiệu Washi
lead: Một trình soạn Markdown tôi muốn có cho chính mình, trên mọi thiết bị tôi dùng, miễn phí và không phải đăng ký gì cả.
---

## Vì sao tôi làm ra nó {#why}

Tôi đã dùng Typora nhiều năm và nhìn chung khá hài lòng. Rồi tôi tự hỏi liệu nó có cho tôi mọi thứ mình cần không, và câu trả lời là “không”, vì hai lẽ.

- Tôi muốn dùng cùng một trình soạn trên điện thoại, nhưng Typora không có ứng dụng di động.
- Một giấy phép dùng được trên ba thiết bị. Thêm thiết bị mới nghĩa là phải bỏ một trong số đó. Mà sao một trình soạn văn bản lại phải tốn tiền chứ?

Tất nhiên là có những trình soạn khác. Obsidian là một lựa chọn tốt, nhưng đồng bộ và xuất bản là [dịch vụ trả phí](/obsidian-alternative/). Dường như giờ ai cũng đã tự viết một trình soạn cho riêng mình, nhưng những cái tôi thử thì hoặc phải trả tiền, hoặc thiếu thứ tôi dùng hằng ngày.

Vậy nên tôi viết Washi. Giờ đây tôi viết bằng nó mỗi ngày.

## Washi cam kết điều gì {#promises}

- **Miễn phí, trên mọi nền tảng.** Mac, Windows, Linux, iPhone và iPad, và Android. Không bản dùng thử, không gói trả phí, không khóa bản quyền. Nó sẽ không trở thành sản phẩm thương mại.
- **Ghi chú của bạn là tệp thuần.** Mỗi ghi chú là một tệp `.md` trong thư mục bạn chọn. Bất kỳ trình soạn nào khác cũng mở được, hôm nay và cả hai mươi năm sau.
- **Không tài khoản, không theo dõi.** Không thu thập dữ liệu sử dụng, không phân tích, không quảng cáo. Ứng dụng chỉ kết nối mạng khi bạn yêu cầu: để đồng bộ với Git, hiển thị một ảnh trên web mà ghi chú liên kết tới, hoặc tải Pandoc.
- **Không tự động cập nhật.** Phiên bản mới đến từ cửa hàng ứng dụng, Homebrew hoặc GitHub, khi bạn chọn cài đặt.
- **Mã nguồn mở.** Mã nguồn ở trên [GitHub](https://github.com/alexrett/washi). Nếu bạn không tin bản dựng sẵn, hãy tự dựng.

## Nó làm được gì {#features}

- Markdown trông như văn bản hoàn chỉnh ngay khi bạn gõ: bảng, danh sách việc cần làm, mã có tô sáng, chú thích cuối trang, liên kết giữa các ghi chú. Một phím là chuyển sang mã nguồn.
- Công thức bằng LaTeX và sơ đồ Mermaid được vẽ ngay trong ghi chú.
- Xuất sang PDF, Word, HTML, EPUB và LaTeX.
- Kiểm tra chính tả của chính hệ thống bạn, bằng ngôn ngữ của bạn.
- Trang chiếu đơn giản viết bằng Markdown, theo phong cách [Marp](https://marp.app/).
- Một trợ lý dùng công cụ AI bạn đã có, như Claude Code, Codex, Gemini CLI hoặc Ollama, ngay trong ứng dụng máy tính. Washi không có dịch vụ AI riêng.
- Ít thứ làm bạn phân tâm: gần như mọi thao tác đều có phím tắt, có chế độ tập trung và chế độ máy đánh chữ, cỡ chữ đổi chỉ bằng một tổ hợp phím.
- Bảng màu sáng và tối, cùng chủ đề của riêng bạn.
- Không cần lưu thủ công. Bắt đầu gõ là ghi chú đã được giữ trong ứng dụng cho tới khi bạn đặt cho nó một chỗ trên ổ đĩa, giống cách Sublime Text làm.
- Ba cách để có ghi chú trên nhiều thiết bị:
  - gửi ghi chú qua bất kỳ ứng dụng nào trên thiết bị;
  - để thư mục trong iCloud Drive, Dropbox, OneDrive hoặc dịch vụ đồng bộ thư mục khác;
  - đồng bộ với Git. Git được tích hợp sẵn trong ứng dụng cho điện thoại và máy tính bảng. Trên máy tính, Washi dùng Git bạn đã cài, có trình hỗ trợ ngay trong ứng dụng.
- Đang làm: bố cục cho iPhone Duo màn hình gập.

Mọi thứ đều được mô tả từng bước trong [hướng dẫn sử dụng](/docs/).

## Nó được làm ra sao {#how}

Washi được viết bằng Rust và tự vẽ giao diện bằng [GPUI](https://www.gpui.rs/), framework đứng sau trình soạn [Zed](https://zed.dev/). Bên trong không có trang web nào: nó khởi động nhanh và luôn nhẹ.

Một bộ mã phục vụ cả năm nền tảng. GPUI chạy trên Mac, Windows và Linux; với iPhone, iPad và Android, Washi dùng các bản chuyển thể riêng của nó. Giao diện được dịch sang 34 ngôn ngữ, và trang web này cũng vậy.

Dòng mã đầu tiên được viết vào ngày 29 tháng 11 năm 2026, và phiên bản 1.0 ra mắt ngay trong ngày. Trong tuần đầu tiên, Washi có 14 bản phát hành. Phần lớn mã được viết cùng một trợ lý lập trình AI: lập trình viên nào có lòng tự trọng cũng phải viết một trình soạn văn bản vào lúc nào đó, và đây là của tôi.

Mỗi bản phát hành được dựng cho cả năm nền tảng trên các máy dựng miễn phí của GitHub. Việc này tốn thời gian, nên các bản phát hành sẽ ra mỗi hai đến bốn tuần.

## Sắp tới có gì {#next}

- Ứng dụng nhỏ hơn: các bản dựng vẫn còn mang nhiều thông tin gỡ lỗi.
- Mở tệp lớn nhanh hơn.
- Trau chuốt trên mọi nền tảng. Tôi chủ yếu thử nghiệm trên Mac và iPhone; Windows, Linux và Android chạy được, nhưng cần được chăm chút thêm.
- Cảm giác dùng tốt hơn nói chung, ở những chi tiết nhỏ.
- Thêm kiểm thử tự động trên mọi nền tảng.

## Lời cảm ơn {#thanks}

Washi sẽ không thể có nếu không có đội ngũ và cộng đồng Zed cùng GPUI của họ. Nó cũng dựa trên [Typst](https://typst.app/) cho PDF và trang chiếu, RaTeX cho công thức, merman cho Mermaid, cosmic-text cho văn bản, syntect và tree-sitter để tô sáng mã, libgit2 cho Git trên điện thoại, [Pandoc](https://pandoc.org/) cho EPUB và LaTeX, cùng nhiều dự án mã nguồn mở khác.

## Tham gia {#join}

Nếu cách làm này gần gũi với bạn, xin chào mừng. Hãy dùng Washi, [báo lỗi và gửi ý tưởng](https://github.com/alexrett/washi/issues), và gửi thay đổi trên [GitHub](https://github.com/alexrett/washi). Viết lách nên thoải mái, trên mọi thiết bị, và miễn phí.
