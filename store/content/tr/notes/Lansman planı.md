# Lansman planı

**2.0** sürümü pazartesi çıkıyor.

| Görev | Sorumlu | Durum |
|---|---|---|
| Açılış sayfası | Ayşe | Bitti |
| Ekran görüntüleri | Mehmet | Sürüyor |
| Basın bülteni | Zeynep | Gelecek hafta |

- [x] Özellikleri dondur
- [ ] Telefonlarda son testler

```python
from datetime import date

def days_left(launch: date) -> int:
    # Sürüme kalan gün sayısı
    return (launch - date.today()).days
```
