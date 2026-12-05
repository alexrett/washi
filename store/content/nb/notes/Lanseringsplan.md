# Lanseringsplan

Versjon **2.0** kommer på mandag.

| Oppgave | Ansvarlig | Status |
|---|---|---|
| Landingsside | Anna | Ferdig |
| Skjermbilder | Magnus | Pågår |
| Pressemelding | Julie | Neste uke |

- [x] Frys funksjonene
- [ ] Siste testing på telefoner

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dager igjen til lanseringen
    return (launch - date.today()).days
```
