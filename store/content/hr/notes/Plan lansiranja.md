# Plan lansiranja

Verzija **2.0** izlazi u ponedjeljak.

| Zadatak | Tko | Status |
|---|---|---|
| Web-stranica | Ana | Gotovo |
| Snimke zaslona | Marko | U tijeku |
| Priopćenje za medije | Julija | Idući tjedan |

- [x] Zamrznuti značajke
- [ ] Završno testiranje na mobitelima

```python
from datetime import date

def days_left(launch: date) -> int:
    # Broj dana do izlaska
    return (launch - date.today()).days
```
