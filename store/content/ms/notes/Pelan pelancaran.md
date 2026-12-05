# Pelan pelancaran

Versi **2.0** dilancarkan pada hari Isnin.

| Tugasan | PIC | Status |
|---|---|---|
| Halaman utama | Aisyah | Siap |
| Tangkapan skrin | Faiz | Sedang dibuat |
| Kenyataan media | Nurul | Minggu depan |

- [x] Bekukan ciri
- [ ] Ujian akhir pada telefon

```python
from datetime import date

def days_left(launch: date) -> int:
    # Hari sehingga pelancaran
    return (launch - date.today()).days
```
