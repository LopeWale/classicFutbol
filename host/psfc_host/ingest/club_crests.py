"""Resolve team artwork independently of fixture imports and saved worlds."""
import json
import threading
import time
from http.client import HTTPException
from urllib.request import urlopen

from psfc_host.catalogue.clubs import ClubCatalogue

SOURCES = (
    "https://fantasy.premierleague.com/api/bootstrap-static/",
    "https://raw.githubusercontent.com/steinim/fpl-data/main/data/bootstrap-static.json",
)
ALIASES = {
    "bournemouth": "Bournemouth", "brighton": "Brighton", "leeds": "Leeds",
    "man-city": "Man City", "man-utd": "Man Utd", "newcastle": "Newcastle",
    "nottm-forest": "Nott'm Forest", "tottenham": "Spurs",
}


def team_codes(teams, catalogue):
    # Season IDs get reassigned. Require both the name and abbreviation.
    clubs = {(name, club.short_name): cid for cid, club in catalogue.clubs.items()
             for name in (club.name, ALIASES.get(cid, club.name))}
    result = {}
    for team in teams:
        cid = clubs.get((team["name"], team["short_name"]))
        if cid is None:
            continue
        code = team["code"]
        if type(code) is not int or not 0 < code < 1_000_000 or cid in result or code in result.values():
            raise ValueError("Invalid or ambiguous team code")
        result[cid] = code
    if not result:
        raise ValueError("No matching clubs")
    return result


class ClubCrests:
    def __init__(self):
        self.lock = threading.Lock()
        self.codes = {}
        self.retry_at = 0

    def get(self):
        with self.lock:
            now = time.monotonic()
            if now < self.retry_at:
                return self.codes
            for url in SOURCES:
                try:
                    with urlopen(url, timeout=2) as response:
                        teams = json.loads(response.read(5_000_000))["teams"]
                    codes = team_codes(teams, ClubCatalogue())
                except (OSError, HTTPException, ValueError, KeyError, TypeError):
                    continue
                self.codes = {**self.codes, **codes}
                self.retry_at = now + 86400
                break
            else:
                self.retry_at = now + 300
            return self.codes
