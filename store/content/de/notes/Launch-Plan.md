# Launch-Plan

Version **2.0** erscheint am Montag.

| Aufgabe | Zuständig | Status |
|---|---|---|
| Landingpage | Anna | Erledigt |
| Screenshots | Markus | In Arbeit |
| Pressemitteilung | Julia | Nächste Woche |

- [x] Funktionsumfang einfrieren
- [ ] Letzte Tests auf Handys

```python
from datetime import date

def days_left(launch: date) -> int:
    # Tage bis zum Release
    return (launch - date.today()).days
```
