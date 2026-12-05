# Piano di lancio

La versione **2.0** esce lunedì.

| Attività | Responsabile | Stato |
|---|---|---|
| Landing page | Anna | Fatto |
| Screenshot | Marco | In corso |
| Comunicato stampa | Giulia | Settimana prossima |

- [x] Congelare le funzionalità
- [ ] Test finali sui telefoni

```python
from datetime import date

def days_left(launch: date) -> int:
    # Giorni al rilascio
    return (launch - date.today()).days
```
