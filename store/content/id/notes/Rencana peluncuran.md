# Rencana peluncuran

Versi **2.0** dirilis hari Senin.

| Tugas | PIC | Status |
|---|---|---|
| Halaman arahan | Dewi | Selesai |
| Tangkapan layar | Budi | Dikerjakan |
| Siaran pers | Sari | Minggu depan |

- [x] Bekukan fitur
- [ ] Uji akhir di ponsel

```python
from datetime import date

def days_left(launch: date) -> int:
    # Hari menuju rilis
    return (launch - date.today()).days
```
