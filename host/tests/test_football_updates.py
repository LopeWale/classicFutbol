"""Public updates must stay independent of the playable season."""
import io
import json
from http.client import IncompleteRead

import pytest

from fastapi.testclient import TestClient

from psfc_host.api.app import create_app
from psfc_host.ingest import football_updates as updates
from psfc_host.ledger.projections import project_standings
from psfc_host.seed import DEFAULT_WORLD_ID


def test_confirmed_table_ignores_cups_and_pending_scores_and_preserves_ties():
    clubs = {key: {"name": key, "short_name": key, "primary_color": "#fff"} for key in "abcd"}

    def fixture(id_, home, away, score, stage="league"):
        return {"seq": int(id_), "type": "fixture_created", "aggregate_id": id_, "payload": {
            "fixture_id": id_, "stage": stage, "home_club_id": home,
            "away_club_id": away, "real_reference_score": score,
        }}

    data = project_standings([
        fixture("1", "a", "b", [2, 1]), fixture("2", "d", "c", [1, 2]),
        fixture("3", "b", "a", [10, 0], "final"), fixture("4", "a", "c", None),
    ], clubs, {"a"})
    real = data["real_standings"]
    assert [(r["position"], r["club_id"], r["points"], r["gd"]) for r in real] == [
        (1, "a", 3, 1), (1, "c", 3, 1), (3, "b", 0, -1), (3, "d", 0, -1),
    ]
    assert all(r["played"] == 1 for r in real)
    assert all(r["played"] == 0 and r["points"] == 0 for r in data["standings"])


def test_reject_untrusted_feeds_and_links(monkeypatch):
    calls = []
    def read(url, timeout):
        calls.append(url)
        return io.BytesIO(json.dumps({"articles": [
            {"published": "2026-12-21T10:00Z", "headline": "Match report", "links": {"web": {"href": link}}}
            for link in ("javascript:alert(1)", "https://espn.com.example.com/", "https://www.espn.com/soccer/")
        ]}).encode())
    monkeypatch.setattr(updates, "urlopen", read)
    client = TestClient(create_app(db_path=":memory:"))
    path = "/api/football-updates?feed="
    assert client.get(path + "https://example.com").status_code == 404
    assert client.get(path + "fa-cup&month=2025-08").status_code == 400
    assert not calls
    articles = client.get(path + "news").json()["items"]
    assert [item["url"] for item in articles] == ["https://www.espn.com/soccer/"]


@pytest.mark.parametrize("failure", [TimeoutError(), IncompleteRead(b"partial")])
def test_cup_failure_does_not_erase_fixtures_or_change_the_parallel_draw(monkeypatch, failure):
    match = {
        "date": "2027-01-08T19:30Z", "season": {"slug": "third-round"},
        "status": {"type": {"state": "post", "shortDetail": "FT"}},
        "competitions": [{"competitors": [
            {"homeAway": "away", "team": {"displayName": "Visitors"}, "score": "2"},
            {"homeAway": "home", "team": {"displayName": "Hosts"}, "score": "1"},
        ]}],
    }
    calls = []
    def read(url, timeout):
        calls.append(url)
        if len(calls) > 1:
            raise failure
        return io.BytesIO(json.dumps({"events": [
            match, {}, {**match, "competitions": []}, {**match, "date": "2027-02-01T01:00Z"},
        ]}).encode())
    monkeypatch.setattr(updates, "urlopen", read)
    client = TestClient(create_app(db_path=":memory:"))
    overview = f"/api/worlds/{DEFAULT_WORLD_ID}/overview"
    before = client.get(overview).json()
    path = "/api/football-updates?feed=fa-cup&month=2027-01"
    result = client.get(path).json()
    assert "eng.fa/scoreboard?dates=20270101-20270131" in calls[0]
    row, = result["items"]
    assert row["round"] == "Third round"
    assert (row["home"], row["home_goals"], row["away"], row["away_goals"]) == ("Hosts", 1, "Visitors", 2)
    assert client.get(path).json() == result
    assert len(calls) == 1
    cache = updates.FootballUpdates()
    cache.cache["fa-cup", "2027-01"] = (0, result)
    assert cache.get("fa-cup", "2027-01") == {**result, "available": False}
    assert cache.get("league-cup", "2027-01") == {"available": False}
    after = client.get(overview).json()
    assert after["total_events"] == before["total_events"]
    assert after["fixtures"] == before["fixtures"]
