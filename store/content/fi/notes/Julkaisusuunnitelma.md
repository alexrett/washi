# Julkaisusuunnitelma

Versio **2.0** julkaistaan maanantaina.

| Tehtävä | Vastuu | Tila |
|---|---|---|
| Aloitussivu | Anna | Valmis |
| Kuvakaappaukset | Mikko | Työn alla |
| Lehdistötiedote | Julia | Ensi viikolla |

- [x] Jäädytä ominaisuudet
- [ ] Viimeiset testit puhelimilla

```python
from datetime import date

def days_left(launch: date) -> int:
    # Päiviä julkaisuun
    return (launch - date.today()).days
```
