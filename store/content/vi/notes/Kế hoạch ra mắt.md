# Kế hoạch ra mắt

Phiên bản **2.0** ra mắt vào thứ Hai.

| Việc | Phụ trách | Trạng thái |
|---|---|---|
| Trang giới thiệu | Lan | Xong |
| Ảnh chụp màn hình | Minh | Đang làm |
| Thông cáo báo chí | Hoa | Tuần sau |

- [x] Chốt tính năng
- [ ] Kiểm thử lần cuối trên điện thoại

```python
from datetime import date

def days_left(launch: date) -> int:
    # Số ngày đến khi phát hành
    return (launch - date.today()).days
```
