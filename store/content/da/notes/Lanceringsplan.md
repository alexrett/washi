# Lanceringsplan

Version **2.0** udkommer på mandag.

| Opgave | Ansvarlig | Status |
|---|---|---|
| Landingsside | Anna | Færdig |
| Skærmbilleder | Mads | I gang |
| Pressemeddelelse | Julie | Næste uge |

- [x] Frys funktionerne
- [ ] Sidste test på telefoner

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dage til udgivelsen
    return (launch - date.today()).days
```
