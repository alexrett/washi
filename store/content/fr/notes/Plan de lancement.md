# Plan de lancement

La version **2.0** sort lundi.

| Tâche | Responsable | Statut |
|---|---|---|
| Page d'accueil | Anna | Fait |
| Captures d'écran | Marc | En cours |
| Communiqué | Julie | Semaine prochaine |

- [x] Geler les fonctionnalités
- [ ] Derniers tests sur téléphone

```python
from datetime import date

def days_left(launch: date) -> int:
    # Jours avant la sortie
    return (launch - date.today()).days
```
