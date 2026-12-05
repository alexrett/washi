# Plan de lanzamiento

La versión **2.0** sale el lunes.

| Tarea | Responsable | Estado |
|---|---|---|
| Página de inicio | Ana | Hecho |
| Capturas | Marcos | En curso |
| Nota de prensa | Julia | Próxima semana |

- [x] Congelar las funciones
- [ ] Pruebas finales en móviles

```python
from datetime import date

def days_left(launch: date) -> int:
    # Días hasta el lanzamiento
    return (launch - date.today()).days
```
