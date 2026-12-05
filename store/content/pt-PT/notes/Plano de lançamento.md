# Plano de lançamento

A versão **2.0** sai na segunda-feira.

| Tarefa | Responsável | Estado |
|---|---|---|
| Página inicial | Ana | Feito |
| Capturas de ecrã | Marco | Em curso |
| Comunicado | Júlia | Próxima semana |

- [x] Congelar as funcionalidades
- [ ] Testes finais nos telemóveis

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dias até ao lançamento
    return (launch - date.today()).days
```
