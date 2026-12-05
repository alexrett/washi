# Indulási terv

A **2.0** verzió hétfőn jelenik meg.

| Feladat | Felelős | Állapot |
|---|---|---|
| Nyitóoldal | Anna | Kész |
| Képernyőképek | Márk | Folyamatban |
| Sajtóközlemény | Júlia | Jövő héten |

- [x] Funkciók befagyasztása
- [ ] Végső tesztelés telefonokon

```python
from datetime import date

def days_left(launch: date) -> int:
    # Napok a megjelenésig
    return (launch - date.today()).days
```
