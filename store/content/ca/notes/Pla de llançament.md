# Pla de llançament

La versió **2.0** surt dilluns.

| Tasca | Responsable | Estat |
|---|---|---|
| Pàgina d'inici | Anna | Fet |
| Captures | Marc | En curs |
| Nota de premsa | Júlia | La setmana vinent |

- [x] Congelar les funcions
- [ ] Proves finals als mòbils

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dies fins al llançament
    return (launch - date.today()).days
```
