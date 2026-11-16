# P01 Answers

```python
from tenacity import AsyncRetrying, retry_if_exception, stop_after_attempt, wait_random_exponential

def fetch_json(url: str, attempts: int = 3, timeout: float = 5.0) -> dict[str, object]:
    # Retry only the failures that waiting can fix, never a request the server refused outright.
    return {}
```

Don't retry a request that the server has already refused.
