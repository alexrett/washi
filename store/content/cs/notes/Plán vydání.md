# Plán vydání

Verze **2.0** vychází v pondělí.

| Úkol | Kdo | Stav |
|---|---|---|
| Webová stránka | Anna | Hotovo |
| Snímky obrazovky | Marek | Rozpracováno |
| Tisková zpráva | Julie | Příští týden |

- [x] Zmrazit funkce
- [ ] Závěrečné testy na telefonech

```python
from datetime import date

def days_left(launch: date) -> int:
    # Počet dní do vydání
    return (launch - date.today()).days
```
