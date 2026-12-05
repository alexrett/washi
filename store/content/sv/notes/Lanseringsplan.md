# Lanseringsplan

Version **2.0** släpps på måndag.

| Uppgift | Ansvarig | Status |
|---|---|---|
| Landningssida | Anna | Klar |
| Skärmbilder | Erik | Pågår |
| Pressmeddelande | Julia | Nästa vecka |

- [x] Frys funktionerna
- [ ] Sista testerna på mobiler

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dagar kvar till lanseringen
    return (launch - date.today()).days
```
