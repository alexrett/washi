# Plán vydania

Verzia **2.0** vychádza v pondelok.

| Úloha | Kto | Stav |
|---|---|---|
| Webová stránka | Anna | Hotovo |
| Snímky obrazovky | Marek | Rozpracované |
| Tlačová správa | Júlia | Budúci týždeň |

- [x] Zmraziť funkcie
- [ ] Záverečné testy na telefónoch

```python
from datetime import date

def days_left(launch: date) -> int:
    # Počet dní do vydania
    return (launch - date.today()).days
```
