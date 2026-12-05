# Plan premiery

Wersja **2.0** wychodzi w poniedziałek.

| Zadanie | Kto | Status |
|---|---|---|
| Strona produktu | Anna | Gotowe |
| Zrzuty ekranu | Marek | W toku |
| Informacja prasowa | Julia | Za tydzień |

- [x] Zamrozić funkcje
- [ ] Ostatnie testy na telefonach

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dni do premiery
    return (launch - date.today()).days
```
