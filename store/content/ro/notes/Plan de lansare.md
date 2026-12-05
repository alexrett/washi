# Plan de lansare

Versiunea **2.0** apare luni.

| Sarcină | Responsabil | Stare |
|---|---|---|
| Pagina de start | Ana | Gata |
| Capturi de ecran | Mihai | În lucru |
| Comunicat de presă | Ioana | Săptămâna viitoare |

- [x] Înghețăm funcțiile
- [ ] Testele finale pe telefoane

```python
from datetime import date

def days_left(launch: date) -> int:
    # Zile până la lansare
    return (launch - date.today()).days
```
