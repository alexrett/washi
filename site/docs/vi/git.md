---
title: Đồng bộ ghi chú bằng Git trong Washi, máy tính và di động
description: Thiết lập Git trong Washi: commit, pull, push và đồng bộ từ thanh bên trên Mac, Windows và Linux, và đồng bộ qua HTTPS hoặc SSH trên iPhone, iPad và Android.
nav: Git và đồng bộ
h1: Git và đồng bộ
lead: Lưu ghi chú trong kho Git và những ghi chú đó sẽ có mặt trên mọi máy tính và điện thoại, kèm toàn bộ lịch sử.
---

Washi không có đám mây riêng. Để có cùng một bộ ghi chú ở mọi nơi, hãy lưu chúng trong một kho Git, ví dụ một kho riêng tư trên GitHub, GitLab hoặc máy chủ của riêng bạn. Trên iPhone và iPad, iCloud Drive là lựa chọn còn lại.

## Trên máy tính {#on-the-computer}

### Những gì bạn cần {#what-you-need}

Washi chạy lệnh `git` đã cài trên máy tính, nên các cài đặt Git, khóa SSH và mật khẩu đã lưu của bạn đều được áp dụng.

| Hệ thống | Cài Git |
|---|---|
| macOS | Chạy `xcode-select --install` trong Terminal, hoặc `brew install git` |
| Windows | Cài [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` hoặc gói của bản phân phối bạn dùng |

### Thiết lập kho {#set-up-a-repository}

Nếu ghi chú của bạn đã nằm trong một kho, hãy chuyển thẳng tới bước 3.

1. Tạo một kho riêng tư trống, ví dụ trên GitHub: **New repository**, đặt tên là `notes`, chọn **Private**.
2. Clone kho trong terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Trong Washi, chọn Tệp → Mở thư mục (<kbd>cmd-shift-o</kbd>) và chọn thư mục đó.

Lúc này, phần dưới cùng của tab **Tệp** trong thanh bên hiển thị bảng Git: nhánh, số tệp đã thay đổi, một ô cho thông điệp commit và bốn nút.

Ghi chú chưa nằm trong kho nào có thể được biến thành kho bằng `git init` trong thư mục của chúng, sau đó là `git remote add origin <address>`.

### Bảng Git {#the-git-panel}

| Nút | Tác dụng | Tương đương với |
|---|---|---|
| Commit | Lưu mọi thay đổi trong thư mục vào lịch sử. | `git add -A` và `git commit` |
| Pull | Lấy các commit từ máy chủ về, giữ lại những thay đổi chưa commit của bạn. | `git pull --rebase --autostash` |
| Push | Gửi các commit của bạn lên máy chủ. | `git push` |
| Đồng bộ | Commit, rồi Pull, rồi Push, dừng lại ở lỗi đầu tiên. | cả ba |

- **Thông điệp commit** không bắt buộc. Nếu để trống, Washi tự viết một thông điệp từ tên tệp, ví dụ “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> trong ô thông điệp sẽ commit.
- **Khi không có remote**, Đồng bộ chỉ commit.
- **Một nhánh chưa từng được push** sẽ được gửi lên `origin` (hoặc remote duy nhất) và được đặt để theo dõi remote đó, giống như `git push -u origin <branch>`.

Phần lớn thời gian, **Đồng bộ** là nút duy nhất bạn cần: viết, nhấn Đồng bộ, và máy tính kia sẽ nhận ghi chú ở lần Đồng bộ tiếp theo.

### Chữ cái cạnh tệp trong thanh bên {#file-letters-in-the-sidebar}

| Chữ cái | Ý nghĩa |
|---|---|
| M | Đã sửa từ lần commit gần nhất |
| A | Đã thêm vào commit tiếp theo |
| U | Mới, chưa có trong Git |
| R | Đã đổi tên |
| D | Đã xóa |
| ! | Đang xung đột |

Thư mục có thay đổi bên trong cũng được đánh dấu.

### Xung đột {#conflicts}

Khi cùng những dòng đó bị thay đổi trên hai máy tính, Pull hoặc Đồng bộ sẽ dừng lại và báo cho bạn, ví dụ “Rebase đã dừng: có xung đột trong 1 tệp. Hãy sửa rồi nhấn Tiếp tục.” Các tệp bị xung đột được đánh dấu `!`.

1. Mở từng ghi chú được đánh dấu. Git đã đặt cả hai phiên bản vào đó, giữa các dòng đánh dấu:
  ```text
  <<<<<<< HEAD
  Văn bản từ máy chủ
  =======
  Văn bản của bạn
  >>>>>>> Commit của bạn
  ```
2. Sửa ghi chú để giữ lại phần bạn muốn, xóa các dòng đánh dấu và lưu.
3. Nhấn **Tiếp tục**.

**Hủy bỏ** thì bỏ cuộc và đưa mọi thứ về như trước khi Pull.

### Đăng nhập {#signing-in}

Nếu Washi báo “Git không thể đăng nhập vào remote.”, thì Git trên máy tính này chưa có quyền truy cập kho. Hãy thiết lập một lần trong terminal; sau đó Washi dùng chính thông tin đăng nhập đó. Bất kỳ cách nào sau đây đều được:

- **GitHub CLI:** `gh auth login`, rồi `gh auth setup-git`.
- **SSH:** tạo khóa bằng `ssh-keygen -t ed25519`, thêm khóa công khai vào tài khoản của bạn (trên GitHub: Settings → SSH and GPG keys), và clone bằng địa chỉ `git@github.com:you/notes.git`.
- **Trình quản lý thông tin đăng nhập:** Git for Windows và Chuỗi khóa của Mac ghi nhớ mật khẩu hoặc token sau lần `git pull` đầu tiên trong terminal.

## Trên iPhone, iPad và Android {#on-iphone-ipad-and-android}

Ứng dụng di động không cần cài Git: tính năng đồng bộ có sẵn bên trong.

### Đăng nhập bằng GitHub {#sign-in-with-github}

1. Mở Cài đặt → **Nơi lưu ghi chú** → **Kho Git**.
2. Chạm **Đăng nhập bằng GitHub**, rồi **Sao chép mã và mở GitHub**.
3. Dán mã vào trang GitHub và cho phép truy cập. Washi chờ và tự tiếp tục.
4. Chọn một kho cho ghi chú, hoặc chạm **Kho mới** để tạo kho; kho có thể là riêng tư.

Washi clone kho vào một thư mục trên thiết bị và lưu ghi chú của bạn ở đó.

### Bất kỳ máy chủ Git nào khác {#any-other-git-server}

Chọn **Máy chủ khác** hoặc **Thiết lập thủ công**, rồi điền:

- **Địa chỉ**: `https://…/notes.git` hoặc `git@…:you/notes.git`.
- **Nhánh**: để trống để dùng nhánh mặc định của kho.
- Với địa chỉ HTTPS, **Tên người dùng** và **Mã truy cập**: một mã truy cập cá nhân có quyền đọc và ghi vào kho. Mã được lưu trong Chuỗi khóa trên iPhone và iPad, và được mã hóa trên Android.
- Với địa chỉ SSH, một **Khóa SSH**: chạm **Tạo khóa**, rồi **Sao chép khóa công khai**, và thêm khóa đó vào máy chủ. Trên GitHub, đó là Settings → SSH and GPG keys, hoặc deploy key của kho với quyền ghi. Hoặc chạm **Dán khóa riêng** để dùng khóa bạn đã có, kèm cụm mật khẩu nếu khóa có.
- **Tên tác giả** và **Email tác giả** cho các commit của bạn.

Sau đó chạm **Sao chép và dùng**.

### Cách đồng bộ trên di động hoạt động {#how-mobile-sync-works}

- Khi bật **Tự động đồng bộ**, Washi đồng bộ khi mở ứng dụng và sau khi bạn rời khỏi một ghi chú.
- Nút **Đồng bộ** trong Cài đặt đồng bộ bất cứ lúc nào.
- Đồng bộ sẽ commit thay đổi của bạn, lấy thay đổi từ máy chủ về và gửi thay đổi của bạn lên.
- Đồng bộ không bao giờ dừng vì xung đột. Khi một ghi chú bị thay đổi ở cả hai phía, phiên bản của bạn được giữ nguyên và phiên bản trên máy chủ được lưu bên cạnh thành `Plan (conflict 3f2a9c1).md`. Hãy so sánh hai bản, giữ lại phần bạn muốn và xóa bản sao.
- Nếu khóa SSH của máy chủ không phải khóa trước đây, Washi từ chối kết nối và báo cho bạn, để bảo vệ bạn khỏi máy chủ giả mạo.

## Không dùng Git {#without-git}

- **iCloud Drive** (iPhone, iPad và Mac): trên iOS, chọn Cài đặt → Nơi lưu ghi chú → **iCloud Drive**. Trên Mac, mở thư mục iCloud Drive trong Washi bằng Tệp → Mở thư mục.
- **Bất kỳ thư mục được đồng bộ nào**: thư mục Dropbox, OneDrive, Google Drive hay Syncthing hoạt động như mọi thư mục khác trên máy tính. Hãy mở chúng bằng Tệp → Mở thư mục.
