"""Negative cases for the automatic Premier League feed. No network required."""
from http.client import IncompleteRead

import pytest
from fastapi.testclient import TestClient

from psfc_host.api.app import create_app
from psfc_host.ingest import premier_league as pl
from psfc_host.seed import DEFAULT_WORLD_ID

ROOT = f"/api/worlds/{DEFAULT_WORLD_ID}"


def test_only_final_unrepresented_matches_count_once(tmp_path, monkeypatch):
    client = TestClient(create_app(db_path=tmp_path / "season.db"))
    baseline = client.get(ROOT + "/overview").json()
    schedule = {
        ("hull", "brighton"): (1, 11, "2026-11-22T14:00:00Z", "final", [0, 2]),
        ("liverpool", "man-utd"): (2, 11, "2026-11-22T16:30:00Z", "final", [1, 3]),
        ("brentford", "everton"): (3, 11, "2026-11-23T20:00:00Z", "provisional", [1, 2]),
        ("arsenal", "coventry"): (4, 1, "2026-08-21T19:00:00Z", "final", [0, 9]),
        ("man-city", "arsenal"): (5, 31, "2027-04-01T14:00:00Z", "scheduled", None),
        ("liverpool", "chelsea"): (6, 34, "2027-05-01T14:00:00Z", "scheduled", None),
    }
    calls = []
    def fetch():
        calls.append(True)
        return "test", schedule
    monkeypatch.setattr(pl, "fetch_schedule", fetch)
    assert client.post("/api/worlds/other/sync-season").status_code == 409
    assert not calls
    result = client.post(ROOT + "/sync-season").json()
    assert result["ongoing"]["fix-mw11-bre-eve"]["state"] == "provisional"
    assert client.post(ROOT + "/sync-season").json() == result
    assert len(calls) == 1
    data = client.get(ROOT + "/overview").json()
    fixtures = {f["id"]: f for f in data["fixtures"]}
    assert len(fixtures) == len(baseline["fixtures"]) + 1
    assert fixtures["fix-mw15-liv-che"]["round"] == 34
    assert fixtures["fix-mw31-mci-ars"]["result_source"] == "played_vs_cpu"
    assert fixtures["fix-mw11-hul-bha"]["accepted_away_goals"] == 2
    assert fixtures["fix-mw11-liv-mun"]["accepted_home_goals"] is None
    assert fixtures["fix-mw11-liv-mun"]["real_away_goals"] == 3
    assert fixtures["fix-mw11-bre-eve"]["real_home_goals"] is None
    assert fixtures["fix-mw1-ars-cov"]["accepted_home_goals"] == 3
    old = {x["club_id"]: x for x in baseline["standings"]}
    new = {x["club_id"]: x for x in data["standings"]}
    assert new["man-utd"]["points"] == old["man-utd"]["points"]
    assert new["man-utd"]["real_reference_points"] == old["man-utd"]["real_reference_points"] + 3
    assert new["brighton"]["points"] == old["brighton"]["points"] + 3
    # Retry after a cold start. No second fixture, proposal or points.
    again = TestClient(create_app(db_path=tmp_path / "season.db"))
    again.post(ROOT + "/sync-season")
    assert again.get(ROOT + "/overview").json()["total_events"] == data["total_events"]


def test_sync_returns_the_table_from_the_worker_that_imported_the_final(monkeypatch):
    first = TestClient(create_app(db_path=":memory:"))
    other = TestClient(create_app(db_path=":memory:"))
    monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", {
        ("hull", "brighton"): (1, 11, "2026-11-22T14:00:00Z", "final", [0, 2]),
    }))
    result = first.post(ROOT + "/sync-season?include_overview=true").json()

    def points(data):
        return next(row["points"] for row in data["standings"] if row["club_id"] == "brighton")

    # A subsequent read on another temporary worker would return the seed.
    assert points(result["overview"]) == points(other.get(ROOT + "/overview").json()) + 3
    assert result["overview"]["world"]["id"] == DEFAULT_WORLD_ID
    # Never cache the full table inside the one-minute feed status.
    assert "overview" not in first.post(ROOT + "/sync-season").json()
    first.post(ROOT + "/assignments", json={
        "club_id": "chelsea", "participant_id": "part-che", "display_name": "Chris",
        "effective_from_round": 30,
    }).raise_for_status()
    refreshed = first.post(ROOT + "/sync-season?include_overview=true").json()
    assert any(a["club_id"] == "chelsea" for a in refreshed["overview"]["assignments"])


def test_late_fixtures_use_takeover_round_for_points(monkeypatch):
    client = TestClient(create_app(db_path=":memory:"))
    assert client.post(ROOT + "/assignments", json={
        "club_id": "chelsea", "participant_id": "part-che", "display_name": "Chris",
        "effective_from_round": 30,
    }).status_code == 200
    before = client.get(ROOT + "/overview").json()
    schedule = {
        ("chelsea", "man-city"): (1, 13, "2026-12-05T15:00:00Z", "final", [2, 1]),
        ("man-city", "chelsea"): (2, 30, "2027-03-20T15:00:00Z", "final", [0, 2]),
    }
    monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", schedule))
    client.post(ROOT + "/sync-season").raise_for_status()
    after = client.get(ROOT + "/overview").json()
    fixtures = {f["id"]: f for f in after["fixtures"]}
    assert fixtures["fix-mw13-che-mci"]["accepted_home_goals"] == 2
    assert fixtures["fix-mw30-mci-che"]["result_source"] == "played_vs_cpu"
    assert fixtures["fix-mw30-mci-che"]["accepted_away_goals"] is None
    old = next(x for x in before["standings"] if x["club_id"] == "chelsea")
    new = next(x for x in after["standings"] if x["club_id"] == "chelsea")
    assert new["points"] == old["points"] + 3

    # A second, earlier takeover refreshes open fixtures without moving Chelsea's boundary.
    client.post(ROOT + "/assignments", json={
        "club_id": "man-city", "participant_id": "part-mci", "display_name": "Morgan",
        "effective_from_round": 14,
    }).raise_for_status()
    fixtures = {f["id"]: f for f in client.get(ROOT + "/overview").json()["fixtures"]}
    assert fixtures["fix-mw15-liv-che"]["result_source"] == "imported"
    assert fixtures["fix-mw30-mci-che"]["result_source"] == "played_vs_friend"


def test_unavailable_provider_preserves_saved_world(monkeypatch):
    client = TestClient(create_app(db_path=":memory:"))
    before = client.get(ROOT + "/overview").json()
    def fail():
        raise TimeoutError()
    monkeypatch.setattr(pl, "fetch_schedule", fail)
    assert client.post(ROOT + "/sync-season").json() == {"available": False}
    assert client.get(ROOT + "/overview").json()["fixtures"] == before["fixtures"]


@pytest.mark.parametrize("failure", [TimeoutError(), IncompleteRead(b"partial")])
def test_mirrors_cannot_decide_disputed_score(monkeypatch, failure):
    def mirror(url):
        if url == pl.FPL:
            raise failure
        return {"agreed": 1, "disputed": url}
    monkeypatch.setattr(pl, "read_feed", mirror)
    assert pl.fetch_schedule()[1] == {"agreed": 1}


@pytest.mark.parametrize("bad", [
    {"team_a": 1}, {"team_a": 3}, {"code": 999}, {"kickoff_time": "2025-09-01T10:00:00Z"},
    {"finished": True}, {"started": True, "team_h_score": -1, "team_a_score": 2},
])
def test_invalid_schedule_rejected_before_import(bad, monkeypatch):
    monkeypatch.setattr(pl, "utc_now_iso", lambda: "2026-12-01T00:00:00Z")
    pairs = [(i, j) for i in pl.CLUBS for j in pl.CLUBS if i != j]
    rows = [dict(team_h=h, team_a=a, code=2645195+i, event=1, kickoff_time="2026-09-01T10:00:00Z",
                 started=False, finished=False, finished_provisional=False)
            for i, (h, a) in enumerate(pairs)]
    assert len(pl.normalize(rows)) == 380
    rows[0].update(bad)
    with pytest.raises(ValueError):
        pl.normalize(rows)


def test_postgres_workers_keep_points_and_reject_stale_writes(monkeypatch):
    import os
    import uuid
    import psycopg
    from psfc_host.ledger.postgres import WorldSnapshots

    url = os.getenv("PSFC_TEST_DATABASE_URL")
    if not url:
        pytest.skip("Requires a disposable PostgreSQL database")
    branch = "test-" + uuid.uuid4().hex
    monkeypatch.delenv("PSFC_DB_PATH", raising=False)
    monkeypatch.setenv("PSFC_DATABASE_URL", url)
    monkeypatch.setenv("VERCEL_ENV", "preview")
    monkeypatch.setenv("VERCEL_GIT_COMMIT_REF", branch)
    snapshots = WorldSnapshots(url, "preview/" + branch)
    first = TestClient(create_app())
    before = first.get(ROOT + "/overview").json()
    revision, stale, _ = snapshots.load(b"")
    try:
        monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", {
            ("chelsea", "man-city"): (1, 13, "2026-12-05T15:00:00Z", "final", [2, 1]),
        }))
        fetch = pl.fetch_schedule
        assert first.post(ROOT + "/sync-season").json()["available"]
        assert not snapshots.save(revision, stale)
        second = TestClient(create_app())
        monkeypatch.setattr(pl, "fetch_schedule", lambda: pytest.fail("cold worker refetched fresh feed"))
        assert second.post(ROOT + "/sync-season").json()["available"]
        after = second.get(ROOT + "/overview").json()
        def points(data):
            return next(row["points"] for row in data["standings"] if row["club_id"] == "chelsea")
        assert points(after) == points(before) + 3
        # Expire only the feed. A subsequent unchanged check must leave the
        # world revision usable for a match that was in progress at the time.
        with psycopg.connect(url) as db:
            db.execute("UPDATE psfc_live_feed SET expires=now() WHERE name=%s", (snapshots.name,))
        current, pending, cached = snapshots.load(b"")
        try:
            assert cached is None
            monkeypatch.setattr(pl, "fetch_schedule", fetch)
            assert first.post(ROOT + "/sync-season").json()["available"]
            assert snapshots.save(current, pending)
            assert not snapshots.save(current, pending, {"available": True, "provider": "stale"})
            monkeypatch.setattr(pl, "fetch_schedule", lambda: pytest.fail("fresh status lost on save"))
            assert second.post(ROOT + "/sync-season").json()["provider"] == "test"
        finally:
            pending.close()
    finally:
        stale.close()
        with psycopg.connect(url) as db:
            db.execute("DELETE FROM psfc_world_snapshot WHERE name=%s", (snapshots.name,))


def test_reschedule_crosses_takeover_boundary_in_both_directions(monkeypatch):
    client = TestClient(create_app(db_path=":memory:"))
    client.post(ROOT + "/assignments", json={
        "club_id": "chelsea", "participant_id": "part-che", "display_name": "Chris",
        "effective_from_round": 30,
    }).raise_for_status()
    monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", {
        ("liverpool", "chelsea"): (1, 30, "2027-03-20T15:00:00Z", "final", [2, 1]),
        ("arsenal", "man-city"): (2, 10, "2026-11-07T15:00:00Z", "final", [0, 2]),
    }))
    client.post(ROOT + "/sync-season").raise_for_status()
    fixtures = {f["id"]: f for f in client.get(ROOT + "/overview").json()["fixtures"]}
    assert fixtures["fix-mw15-liv-che"]["result_source"] == "played_vs_cpu"
    assert fixtures["fix-mw15-liv-che"]["accepted_home_goals"] is None
    assert fixtures["fix-mw12-ars-mci"]["accepted_away_goals"] == 2


def test_disputed_stats_keep_score_but_cannot_credit_a_player(monkeypatch):
    stats = [{"identifier": k, "h": [], "a": []} for k in pl.STAT_TYPES]
    goals = stats[0]["h"]
    goals.extend([{"element": 12, "value": 1}, {"element": 99001, "value": 1}])
    events = pl._player_events(stats, [2, 0])
    assert events == (("Goal", "ars-fwd-1"),)
    assert pl._player_events(stats, [1, 0]) is None
    goals[1]["element"] = 12
    assert pl._player_events(stats, [2, 0]) is None
    row = (1, 1, "2026-09-01T15:00:00Z", "final", [2, 0])
    def mirror(url):
        if url == pl.FPL:
            raise OSError()
        return {"fixture": (*row, events if url == pl.MIRRORS[0] else ())}
    monkeypatch.setattr(pl, "read_feed", mirror)
    assert pl.fetch_schedule()[1]["fixture"] == (*row, None)


def test_feed_events_replace_demo_stats_once_and_skip_human_results():
    from psfc_host.ledger.projections import project_player_stats
    from psfc_host.seed import ensure_demo_world

    store = pl.WorldLedgerStore()
    cat = pl.ClubCatalogue()
    ensure_demo_world(store, cat)
    def totals():
        return {p["footballer_id"]: p["inherited"] for p in
                project_player_stats(store.list_events(DEFAULT_WORLD_ID), cat.active_footballers())}
    before = totals()
    schedule = {
        ("arsenal", "coventry"): (1, 1, "2026-08-21T19:00:00Z", "final", [3, 0],
                                  (("Goal", "ars-fwd-1"),) * 3),
        ("man-city", "arsenal"): (2, 31, "2027-04-01T14:00:00Z", "final", [0, 3],
                                   (("Goal", "ars-fwd-1"),) * 3),
    }
    pl.apply_schedule(store, cat, "test", schedule)
    first = store.list_events(DEFAULT_WORLD_ID)
    pl.apply_schedule(store, cat, "test", schedule)
    assert first == store.list_events(DEFAULT_WORLD_ID)
    assert [e["aggregate_id"] for e in first if e["type"] == "league_stats_verified"] == ["fix-mw1-ars-cov"]
    after = totals()
    assert sum(p["goals"] for p in before.values()) == sum(p["goals"] for p in after.values())
    assert after["ars-fwd-1"]["goals"] > before["ars-fwd-1"]["goals"]


def test_provisional_feed_cannot_reopen_confirmed_score(tmp_path, monkeypatch):
    path = tmp_path / "season.db"
    def sync(state):
        monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", {
            ("chelsea", "man-city"): (1, 13, "2026-12-05T15:00:00Z", state, [2, 1]),
        }))
        return TestClient(create_app(db_path=path)).post(ROOT + "/sync-season").json()

    assert sync("final")["available"]
    assert sync("provisional")["ongoing"] == {}


def test_postponement_blocks_old_window_until_confirmed_reschedule():
    from psfc_host.seed import ensure_demo_world

    store = pl.WorldLedgerStore()
    cat = pl.ClubCatalogue()
    ensure_demo_world(store, cat)
    fixture = "fix-mw15-liv-che"
    original = store.get_fixture(fixture)
    assert original["state"] == "open"
    missing = {
        ("liverpool", "chelsea"): (1, None, None, "scheduled", None),
        ("arsenal", "coventry"): (2, None, None, "scheduled", None),
    }
    for _ in range(2):
        pl.apply_schedule(store, cat, "test", missing)
    assert store.get_fixture(fixture)["state"] == "postponed"
    assert store.get_fixture("fix-mw1-ars-cov")["state"] == "accepted"
    assert len([e for e in store.list_events(DEFAULT_WORLD_ID) if e["type"] == "fixture_postponed"]) == 1
    store.expire_overdue_windows(DEFAULT_WORLD_ID, as_of_utc="2027-07-01T00:00:00Z")
    assert store.get_fixture(fixture)["state"] == "postponed"
    # Even if the original slot is reinstated, recover the playing window.
    pl.apply_schedule(store, cat, "test", {
        ("liverpool", "chelsea"): (1, original["round"], original["kickoff_utc"], "scheduled", None),
    })
    assert store.get_fixture(fixture)["state"] == "open"


def test_real_records_do_not_depend_on_playing_a_human_fixture(tmp_path, monkeypatch):
    path = tmp_path / "stats.db"
    client = TestClient(create_app(db_path=path))
    baseline = client.get(ROOT + "/overview").json()
    assert baseline["real_player_stats"] == {"fixtures": 0, "players": []}
    schedule = {
        ("man-city", "arsenal"): (1, 31, "2027-04-01T14:00:00Z", "final", [0, 1],
                                  (("Goal", "ars-fwd-1"), ("Assist", "ars-mid-1"),
                                   ("Save", "ars-gk-1"), ("Save", "ars-gk-1"))),
        ("arsenal", "coventry"): (2, 1, "2026-08-21T19:00:00Z", "final", [3, 0], None),
        ("brentford", "everton"): (3, 11, "2026-11-23T20:00:00Z", "provisional", [1, 0],
                                    (("Goal", "ars-fwd-1"),)),
    }
    monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", schedule))
    first = client.post(ROOT + "/sync-season?include_overview=true").json()["overview"]
    assert first["players"] == baseline["players"]
    assert first["real_player_stats"]["fixtures"] == 1
    rows = first["real_player_stats"]["players"]
    assert len(rows) == 3 and rows[0]["footballer_id"] == "ars-fwd-1"
    assert (rows[0]["goals"], rows[1]["assists"], rows[2]["saves"]) == (1, 1, 2)
    # Cold worker, repeated feed, then a failed feed. No lost or doubled stats.
    second = TestClient(create_app(db_path=path)).post(ROOT + "/sync-season?include_overview=true")
    assert second.json()["overview"]["total_events"] == first["total_events"]

    def offline():
        raise TimeoutError()

    monkeypatch.setattr(pl, "fetch_schedule", offline)
    stale = TestClient(create_app(db_path=path)).post(ROOT + "/sync-season?include_overview=true").json()
    assert stale["available"] is False
    assert stale["overview"]["real_player_stats"] == first["real_player_stats"]


@pytest.mark.parametrize("state,score", [
    ("scheduled", None), ("provisional", [0, 2]), ("final", [1, 2]), ("final", [0, 2]),
])
def test_stale_feed_cannot_move_confirmed_human_match_before_takeover(tmp_path, monkeypatch, state, score):
    path = tmp_path / "confirmed.db"
    client = TestClient(create_app(db_path=path))
    client.post(ROOT + "/assignments", json={
        "club_id": "chelsea", "participant_id": "part-che", "display_name": "Chris",
        "effective_from_round": 30,
    }).raise_for_status()

    def sync(row):
        monkeypatch.setattr(pl, "fetch_schedule", lambda: ("test", {("man-city", "chelsea"): row}))
        with TestClient(create_app(db_path=path)) as worker:
            worker.post(ROOT + "/sync-season").raise_for_status()
            return next(f for f in worker.get(ROOT + "/overview").json()["fixtures"]
                        if f["id"] == "fix-mw30-mci-che")

    before = sync((2, 30, "2027-03-20T15:00:00Z", "final", [0, 2]))
    assert before["real_away_goals"] == 2
    assert before["result_source"] == "played_vs_cpu"
    after = sync((2, 13, "2026-12-05T15:00:00Z", state, score))
    assert after == before


def test_form_uses_rescheduled_kickoffs_after_late_import_and_correction(tmp_path):
    from psfc_host.ledger.projections import project_standings

    path = tmp_path / "form.db"
    store = pl.WorldLedgerStore(path)
    store.create_world(world_id=DEFAULT_WORLD_ID, name="Form", competition_name="League", season_label="2026/27")
    store.create_competition(competition_id=pl.DEFAULT_LEAGUE_ID, world_id=DEFAULT_WORLD_ID,
                             name="League", kind="league")
    cat = pl.ClubCatalogue()
    clubs = {
        cid: {"name": club.name, "short_name": club.short_name, "primary_color": club.primary_color}
        for cid, club in cat.clubs.items()
    }

    def form():
        table = project_standings(store.list_events(DEFAULT_WORLD_ID), clubs)["standings"]
        return next(r["form"] for r in table if r["club_id"] == "hull")

    # The earliest fixture moves to the end. Finals arrive newest first.
    pl.apply_schedule(store, cat, "test", {
        ("hull", "brighton"): (1, 1, "2026-08-21T14:00:00Z", "scheduled", None),
    })
    opponents = ["brighton", "chelsea", "everton", "fulham", "leeds", "liverpool"]
    scores = [[0, 1], [1, 0], [0, 0], [2, 0], [0, 2], [1, 1]]
    pl.apply_schedule(store, cat, "test", {
        ("hull", opponents[i]): (i + 1, i + 1, f"2026-10-{i or 6:02d}T14:00:00Z", "final", scores[i])
        for i in [0, 5, 4, 3, 2, 1]
    })
    assert form() == list("DWLDL")
    store.correct_result_admin(fixture_id="fix-mw2-hul-che", new_home_goals=0, new_away_goals=3)
    store.close()
    store = pl.WorldLedgerStore(path)
    assert form() == list("DWLDL")
    store.close()


def test_score_dispute_preserves_agreed_fixture_without_awarding_points(tmp_path, monkeypatch):
    pair = ("man-city", "arsenal")
    kickoff = "2027-04-01T14:00:00Z"

    def mirror(url):
        if url == pl.FPL:
            raise OSError()
        first = url == pl.MIRRORS[0]
        return {
            pair: (5, 31, kickoff, "final" if first else "live", [1, 2] if first else [0, 0], ()),
            ("arsenal", "man-city"): (6, 32 if first else 33, kickoff, "scheduled", None, None),
        }

    monkeypatch.setattr(pl, "read_feed", mirror)
    client = TestClient(create_app(db_path=tmp_path / "disputed.db"))
    before = client.get(ROOT + "/overview").json()
    data = client.post(ROOT + "/sync-season?include_overview=true").json()
    assert data["available"] and data["coverage"] == 1
    assert data["ongoing"] == {"fix-mw31-mci-ars": {"state": "pending", "score": None}}
    after = data["overview"]
    fixture = next(f for f in after["fixtures"] if f["id"] == "fix-mw31-mci-ars")
    assert fixture["kickoff_utc"] == kickoff
    assert fixture["real_home_goals"] is None and fixture["accepted_home_goals"] is None
    assert fixture["result_source"] == "played_vs_cpu"
    assert after["standings"] == before["standings"]

    # A later agreement fills the same fixture. This is a participant's
    # match, so the real final must never replace the game result.
    final = (5, 31, kickoff, "final", [1, 2], None)
    monkeypatch.setattr(pl, "read_feed", lambda url: {pair: final})
    restarted = TestClient(create_app(db_path=tmp_path / "disputed.db"))
    synced = restarted.post(ROOT + "/sync-season?include_overview=true").json()
    assert not synced["ongoing"]
    matches = [f for f in synced["overview"]["fixtures"] if f["id"] == fixture["id"]]
    assert len(matches) == 1
    assert (matches[0]["real_home_goals"], matches[0]["real_away_goals"]) == (1, 2)
    assert matches[0]["accepted_home_goals"] is None


def test_official_stat_correction_replaces_credit_without_replaying_results(tmp_path):
    from psfc_host.ledger.projections import project_player_stats, project_real_player_stats
    from psfc_host.seed import ensure_demo_world

    path = tmp_path / "corrections.db"
    store = pl.WorldLedgerStore(path)
    cat = pl.ClubCatalogue()
    ensure_demo_world(store, cat)
    clubs = cat.active_footballers()

    def schedule(player):
        return {
            ("arsenal", "coventry"): (1, 1, "2026-08-21T19:00:00Z", "final", [3, 0],
                                      (("Goal", player),) * 3),
            ("man-city", "arsenal"): (2, 31, "2027-04-01T14:00:00Z", "final", [0, 1],
                                       (("Goal", player),)),
        }

    def inherited(events):
        return {p["footballer_id"]: p["inherited"]["goals"]
                for p in project_player_stats(events, clubs)}

    old = schedule("ars-fwd-1")
    revised = schedule("ars-mid-1")
    pl.apply_schedule(store, cat, "FPL", old)
    before = store.list_events(DEFAULT_WORLD_ID)
    fixtures = store.list_fixtures(DEFAULT_WORLD_ID, pl.DEFAULT_LEAGUE_ID)
    pl.apply_schedule(store, cat, "FPL", revised)
    after = store.list_events(DEFAULT_WORLD_ID)
    corrections = after[len(before):]
    assert len(corrections) == 2
    assert {e["supersedes_seq"] for e in corrections} == {
        e["seq"] for e in before if e["type"] in ("league_stats_verified", "league_reference_stats")
    }
    assert store.list_fixtures(DEFAULT_WORLD_ID, pl.DEFAULT_LEAGUE_ID) == fixtures
    real = project_real_player_stats(after, clubs)
    assert real["fixtures"] == 2
    assert [(p["footballer_id"], p["goals"]) for p in real["players"]] == [("ars-mid-1", 4)]
    assert inherited(after)["ars-mid-1"] == inherited(before)["ars-mid-1"] + 3
    assert inherited(after)["ars-fwd-1"] == inherited(before)["ars-fwd-1"] - 3

    # A cold worker must ignore stale mirrors, missing breakdowns and duplicates.
    store.close()
    store = pl.WorldLedgerStore(path)
    pl.apply_schedule(store, cat, "FPL mirrors", old)
    pl.apply_schedule(store, cat, "FPL", {k: (*v[:5], None) for k, v in old.items()})
    pl.apply_schedule(store, cat, "FPL", revised)
    assert store.list_events(DEFAULT_WORLD_ID) == after

    # A subsequent ruling owns the parallel score and career stats even
    # when FPL changes the real scorer again.
    store.correct_result_admin(fixture_id="fix-mw1-ars-cov", new_home_goals=0, new_away_goals=1)
    ruled = store.list_events(DEFAULT_WORLD_ID)
    pl.apply_schedule(store, cat, "FPL", old)
    final = store.list_events(DEFAULT_WORLD_ID)
    assert inherited(final) == inherited(ruled)
    assert store.get_fixture("fix-mw1-ars-cov")["accepted_away_goals"] == 1
    assert project_real_player_stats(final, clubs)["players"][0]["footballer_id"] == "ars-fwd-1"
    store.close()


def test_truncated_feeds_after_restart_preserve_saved_points(tmp_path, monkeypatch):
    path = tmp_path / "season.db"
    with monkeypatch.context() as patch:
        patch.setattr(pl, "fetch_schedule", lambda: ("test", {
            ("chelsea", "man-city"): (1, 13, "2026-12-05T15:00:00Z", "final", [2, 1]),
        }))
        with TestClient(create_app(db_path=path)) as client:
            assert client.post(ROOT + "/sync-season").json()["available"]
            saved = client.get(ROOT + "/overview").json()
            match = next(f for f in saved["fixtures"] if f["id"] == "fix-mw13-che-mci")
            assert (match["accepted_home_goals"], match["accepted_away_goals"]) == (2, 1)

    def truncated(url):
        raise IncompleteRead(b"partial")

    monkeypatch.setattr(pl, "read_feed", truncated)
    with TestClient(create_app(db_path=path)) as client:
        assert client.post(ROOT + "/sync-season").json() == {"available": False}
        after = client.get(ROOT + "/overview").json()
        assert after["standings"] == saved["standings"]
        assert after["total_events"] == saved["total_events"]
