# Plano de lançamento

A versão **2.0** sai na segunda.

| Tarefa | Responsável | Status |
|---|---|---|
| Landing page | Ana | Feito |
| Capturas de tela | Marcos | Em andamento |
| Release de imprensa | Júlia | Semana que vem |

- [x] Congelar as funcionalidades
- [ ] Testes finais nos celulares

```python
from datetime import date

def days_left(launch: date) -> int:
    # Dias até o lançamento
    return (launch - date.today()).days
```
