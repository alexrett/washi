# Launch plan

Version **2.0** goes out on Monday.

| Task | Owner | Status |
|---|---|---|
| Landing page | Anna | Done |
| Screenshots | Mark | In progress |
| Press release | Julia | Next week |

- [x] Freeze the features
- [ ] Final testing on phones

```python
from datetime import date

def days_left(launch: date) -> int:
    # Days until the release
    return (launch - date.today()).days
```
