---
title: Trợ lý Washi: sửa ghi chú bằng công cụ AI của riêng bạn
description: Dùng Claude Code, Codex, Gemini CLI hoặc Ollama trong Washi để cải thiện, rút gọn, dịch, tóm tắt ghi chú hoặc biến thành trang chiếu. Không có dịch vụ AI riêng.
nav: Trợ lý
h1: Trợ lý
lead: Hỏi về một ghi chú, hoặc để công cụ AI cải thiện, rút gọn hay dịch nó. Washi dùng công cụ bạn đã có; Washi không có dịch vụ AI riêng.
---

Trợ lý có trong ứng dụng máy tính trên Mac, Windows và Linux.

## Những gì bạn cần {#what-you-need}

Một trong các công cụ dòng lệnh sau, đã được cài và đăng nhập trên máy tính:

| Công cụ | Tải ở đâu |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), chạy mô hình ngay trên máy tính của bạn, không cần mạng |

Washi tự tìm công cụ. Nếu không tìm thấy công cụ nào, trợ lý sẽ báo cho bạn; hãy cài một công cụ và mở lại Washi. Nếu có nhiều công cụ, hãy chọn trong Cài đặt → Trợ lý, hoặc bằng **Chọn trợ lý…** trong menu của trợ lý.

Văn bản của bạn chỉ được gửi đến công cụ bạn đã chọn, dưới tài khoản của chính bạn. Với Ollama, văn bản không rời khỏi máy tính.

## Mở trợ lý {#open-it}

<kbd>cmd-shift-a</kbd>, Xem → Trợ lý, hoặc nút lấp lánh trên thanh trạng thái. Trợ lý mở ra cạnh ghi chú.

## Hỏi {#ask}

Gõ câu hỏi về ghi chú và nhấn <kbd>enter</kbd>, ví dụ:

- “Kế hoạch này còn những câu hỏi nào chưa giải quyết?”
- “Viết ba tiêu đề cho bài viết này.”
- “Giọng văn của đoạn thứ hai có quá gay gắt không?”

**Dừng** kết thúc câu trả lời sớm. **Xóa cuộc trò chuyện** bắt đầu lại từ đầu.

## Tác vụ {#actions}

Chọn văn bản để chỉ xử lý phần đó; nếu không chọn gì, tác vụ áp dụng cho toàn bộ ghi chú.

| Tác vụ | Tác dụng |
|---|---|
| Cải thiện | Câu chữ rõ ràng, trôi chảy hơn mà vẫn giữ ý |
| Sửa ngữ pháp | Chỉ sửa chính tả, ngữ pháp và dấu câu |
| Đơn giản hóa | Từ ngữ và câu ngắn hơn |
| Ngắn hơn | Cùng các ý đó nhưng ít chữ hơn |
| Dài hơn | Thêm chi tiết và ví dụ |
| Trang trọng hơn | Giọng văn công việc |
| Thân thiện hơn | Giọng văn ấm áp, thoải mái hơn |
| Chỉnh lại định dạng | Tiêu đề, danh sách và khoảng cách nhất quán trong Markdown |
| Tóm tắt | Một bản tóm tắt ngắn |
| Viết tiếp | Viết tiếp từ chỗ văn bản kết thúc |
| Dịch… | Sang ngôn ngữ bạn chọn |
| Thành trang chiếu | Biến văn bản thành [bản trình chiếu](/docs/slides/) |

## Dùng câu trả lời {#use-the-answer}

Dưới mỗi câu trả lời là các nút phù hợp với nó:

- **Thay thế** đặt kết quả của tác vụ vào chỗ vùng chọn hoặc ghi chú.
- **Chèn phía sau** thêm kết quả vào sau văn bản, dùng cho **Viết tiếp**.
- **Mở trong tab mới** đặt kết quả vào một ghi chú mới, như **Thành trang chiếu** làm với bản trình chiếu của nó.
- **Chèn** đặt câu trả lời cho câu hỏi tại con trỏ, hoặc vào chỗ vùng chọn.
- **Sao chép** sao chép câu trả lời.

Một lần <kbd>cmd-z</kbd> sẽ hoàn tác những gì trợ lý đã thay đổi. Chỉnh sửa hoạt động trong chế độ xem định dạng, không hoạt động trong chế độ mã nguồn.

Nếu bạn đã sửa văn bản trong lúc trợ lý đang làm việc, Washi sẽ không thay thế văn bản; hãy sao chép câu trả lời thay vào đó.

## Chọn mô hình {#choose-a-model}

Cài đặt → Trợ lý → **Mô hình cho …** nhận tên mô hình cho từng công cụ, ví dụ `sonnet` cho Claude Code hoặc `llama3.2` cho Ollama. Để trống để dùng mô hình mặc định của công cụ.
