# Lanceringsplan

Versie **2.0** verschijnt maandag.

| Taak | Eigenaar | Status |
|---|---|---|
| Landingspagina | Anna | Klaar |
| Screenshots | Daan | Bezig |
| Persbericht | Julia | Volgende week |

- [x] Functies bevriezen
- [ ] Laatste tests op telefoons

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dagen tot de release
    return (launch - date.today()).days
```
