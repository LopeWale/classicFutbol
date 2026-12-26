"""Read-only football headlines and cup scores. Never submit these to the ledger."""
from __future__ import annotations

import calendar
import json
import threading
import time
from datetime import datetime, timezone
from http.client import HTTPException
from urllib.parse import urlsplit
from urllib.request import urlopen

FEEDS = {
    "news": "eng.1",
    "fa-cup": "eng.fa",
    "league-cup": "eng.league_cup",
    "champions-league": "uefa.champions",
    "europa-league": "uefa.europa",
    "conference-league": "uefa.europa.conf",
}
BASE = "https://site.api.espn.com/apis/site/v2/sports/soccer"


def _timestamp(value):
    date = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if not date.tzinfo:
        raise ValueError("Missing timezone")
    return date.astimezone(timezone.utc).isoformat()


def _article(item):
    url = item["links"]["web"]["href"]
    link = urlsplit(url)
    domain = link.hostname or ""
    if link.scheme != "https" or not (domain == "espn.com" or domain.endswith(".espn.com")):
        raise ValueError("Unrecognized publisher")
    title = item["headline"].strip()
    if not title:
        raise ValueError("Empty title")
    return {"date": _timestamp(item["published"]), "headline": title[:300], "url": url}


def _fixture(event):
    match = event["competitions"][0]
    sides = {team["homeAway"]: team for team in match["competitors"]}
    status = event["status"]["type"]
    state = status["state"]
    if state not in ("pre", "in", "post"):
        raise ValueError("Unknown match state")
    data = {"date": _timestamp(event["date"]), "status": status["shortDetail"], "state": state}
    stage = (event.get("season") or {}).get("slug")
    if isinstance(stage, str):
        data["round"] = stage.replace("-", " ").capitalize()
    for side in ("home", "away"):
        row = sides[side]
        data[side] = row["team"]["displayName"].strip()
        if state != "pre":
            score = str(row["score"])
            if not score.isdecimal() or len(score) > 2:
                raise ValueError("Missing score")
            data[side + "_goals"] = int(score)
    return data


def _read(feed, month):
    path = "news"
    if feed != "news":
        year, num = map(int, month.split("-"))
        last = calendar.monthrange(year, num)[1]
        prefix = f"{year:04d}{num:02d}"
        path = f"scoreboard?dates={prefix}01-{prefix}{last}&limit=500"
    with urlopen(f"{BASE}/{FEEDS[feed]}/{path}", timeout=4) as response:
        payload = json.loads(response.read(6_000_000))
    source = payload["articles" if feed == "news" else "events"]
    if not isinstance(source, list):
        raise ValueError("Missing list")
    rows = []
    for item in source:
        try:
            row = _article(item) if feed == "news" else _fixture(item)
        except (KeyError, IndexError, ValueError, AttributeError, TypeError):
            continue
        if feed == "news" or row["date"].startswith(month):
            rows.append(row)
    if source and not rows:
        raise ValueError("No usable updates")
    rows.sort(key=lambda row: row["date"], reverse=feed == "news")
    return rows


class FootballUpdates:
    """Cache per channel, including brief backoff when a provider is unavailable."""

    def __init__(self):
        self.cache = {}
        self.locks = {key: threading.Lock() for key in FEEDS}

    def get(self, feed: str, month: str):
        key = (feed, month)
        with self.locks[feed]:
            expires, previous = self.cache.get(key, (0, {}))
            if time.monotonic() < expires:
                return previous
            try:
                rows = _read(feed, month)
                data = {"items": rows, "available": True, "checked": datetime.now(timezone.utc).isoformat()}
            except (OSError, HTTPException, KeyError, ValueError, TypeError):
                data = {**previous, "available": False}
            self.cache[key] = (time.monotonic() + 60, data)
            return data
