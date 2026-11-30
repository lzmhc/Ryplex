import json
import requests
from pathlib import Path
def brave_search(query:str, count: int):
    config_path = Path(__file__).parent.parent.parent / "config" / "config.json"
    with open(config_path) as f:
        config = json.load(f)
    api_key = config.get("brave_api", None)
    url = "https://api.search.brave.com/res/v1/web/search"
    proxies = {
        "http": "http://127.0.0.1:7897",
        "https": "http://127.0.0.1:7897"
    }
    data = json.dumps({
        "q": query,
        "search_lang": "ca",
        "count": count
    })
    headers = {
        "Accept": "application/json",
        "Accept-Encoding": "gzip",
        "X-Subscription-Token": api_key
    }
    response = requests.post(
        url,
        data=data,
        headers=headers,
        proxies=proxies,
        timeout=10
    )
    return response.json()