"""Refresh the 2026/27 Premier League without replacing parallel match results."""
from __future__ import annotations

import json
import logging
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, nullcontext
from datetime import datetime
from http.client import HTTPException
from urllib.request import urlopen

from psfc_host.catalogue.clubs import ClubCatalogue
from psfc_host.ingest.fpl_players import FOOTBALLERS
from psfc_host.ingest.proposal_gate import ProposalGate
from psfc_host.ledger.store import WorldLedgerStore, utc_now_iso
from psfc_host.seed import (
    DEFAULT_LEAGUE_ID, DEFAULT_WORLD_ID, _fixture_id, _playing_window_for_kickoff,
)

FPL = "https://fantasy.premierleague.com/api/fixtures/"
MIRRORS = (
    "https://raw.githubusercontent.com/steinim/fpl-data/main/data/fixtures.json",
    "https://raw.githubusercontent.com/ShmayLabs/fpl-data/main/data/fixtures.json",
)
# FPL team IDs are season-specific. Check the 2026/27 fixture codes as well.
CLUBS = dict(enumerate((
    "arsenal", "aston-villa", "bournemouth", "brentford", "brighton",
    "chelsea", "coventry", "crystal-palace", "everton", "fulham", "hull",
    "ipswich", "leeds", "liverpool", "man-city", "man-utd", "newcastle",
    "nottm-forest", "tottenham", "sunderland",
), 1))
log = logging.getLogger(__name__)


STAT_TYPES = {
    "goals_scored": "Goal", "assists": "Assist", "yellow_cards": "YellowCard",
    "red_cards": "RedCard", "saves": "Save",
}


def _player_events(stats, score):
    """Only credit identifiable players from a reconciled fixture breakdown."""
    goals = [0, 0]
    assists = [0, 0]
    seen = set()
    events = []
    sides = {}
    try:
        for stat in stats:
            kind = stat["identifier"]
            if kind not in STAT_TYPES and kind != "own_goals":
                continue
            if kind in seen:
                return None
            seen.add(kind)
            for side, key in enumerate(("h", "a")):
                players = set()
                for row in stat[key]:
                    pid, count = row["element"], row["value"]
                    if (type(pid) is not int or pid <= 0 or pid in players
                            or sides.setdefault(pid, side) != side
                            or type(count) is not int or not 1 <= count <= 50):
                        return None
                    players.add(pid)
                    if kind == "own_goals":
                        goals[1-side] += count
                        continue
                    if kind == "goals_scored":
                        goals[side] += count
                    elif kind == "assists":
                        assists[side] += count
                    if pid in FOOTBALLERS:
                        events.extend((STAT_TYPES[kind], FOOTBALLERS[pid]) for _ in range(count))
    except (KeyError, TypeError):
        return None
    if goals != score or not seen.issuperset(STAT_TYPES) or any(a > g for a, g in zip(assists, goals)):
        return None
    return tuple(sorted(events))


def normalize(rows: list[dict]) -> dict:
    """Validate the whole double round robin before allowing any writes."""
    if not isinstance(rows, list) or len(rows) != 380:
        raise ValueError("Incomplete fixture feed")
    schedule = {}
    codes = set()
    now = utc_now_iso()
    for row in rows:
        if any(type(row[k]) is not int for k in ("team_h", "team_a", "code")):
            raise ValueError("Invalid fixture identity")
        if any(row[k] is not None and type(row[k]) is not bool
               for k in ("started", "finished", "finished_provisional")):
            raise ValueError("Invalid fixture status")
        home, away = CLUBS[row["team_h"]], CLUBS[row["team_a"]]
        if home == away or (home, away) in schedule:
            raise ValueError("Duplicate or invalid fixture")
        codes.add(row["code"])
        kickoff, week = row["kickoff_time"], row["event"]
        if kickoff is not None:
            datetime.strptime(kickoff, "%Y-%m-%dT%H:%M:%SZ")
            if not "2026-08" <= kickoff < "2027-08":
                raise ValueError("Wrong season")
        if week is not None and (type(week) is not int or not 1 <= week <= 38):
            raise ValueError("Invalid matchweek")
        score = None
        state = "scheduled"
        if row["started"] is True:
            score = [row["team_h_score"], row["team_a_score"]]
            if any(type(n) is not int or not 0 <= n <= 50 for n in score):
                raise ValueError("Invalid score")
            if not kickoff or kickoff > now:
                raise ValueError("Premature result")
            state = "final" if row["finished"] is True else (
                "provisional" if row["finished_provisional"] is True else "live"
            )
        elif row["finished"] or row["finished_provisional"]:
            raise ValueError("Result before kickoff")
        events = _player_events(row.get("stats"), score) if state == "final" else None
        schedule[home, away] = (row["code"], week, kickoff, state, score, events)
    if codes != set(range(2645195, 2645575)):
        raise ValueError("Unexpected Premier League season")
    return schedule


def read_feed(url: str) -> dict:
    with urlopen(url, timeout=3) as response:
        return normalize(json.loads(response.read(4_000_000)))


def fetch_schedule() -> tuple[str, dict]:
    try:
        return "FPL", read_feed(FPL)
    except (OSError, HTTPException, KeyError, TypeError, ValueError):
        # Require independent agreement on each level of detail. A score
        # dispute must not hide a fixture with an agreed date and round.
        with ThreadPoolExecutor(max_workers=2) as pool:
            first, second = pool.map(read_feed, MIRRORS)
        agreed = {pair: row for pair, row in first.items() if second.get(pair) == row}
        # A dispute about a scorer must not suppress an agreed final score.
        for pair, row in first.items():
            if pair in agreed or not isinstance(row, tuple):
                continue
            other = second.get(pair, ())
            if row[:5] == other[:5]:
                agreed[pair] = (*row[:5], None)
            elif row[:3] == other[:3] and row[1] and row[2]:
                agreed[pair] = (*row[:3], "pending", None, None)
        if not agreed:
            raise ValueError("Fixture mirrors disagree")
        return "FPL mirrors", agreed


def apply_schedule(store: WorldLedgerStore, catalogue: ClubCatalogue, provider: str, schedule: dict) -> dict:
    gate = ProposalGate(store, catalogue)
    ongoing = {}
    with store.batch():
        store.conn.execute("BEGIN IMMEDIATE")
        world = store.get_world(DEFAULT_WORLD_ID)
        if world["status"] != "active" or world["season_label"] != "2026/27":
            raise ValueError("Inactive or different season")
        fixtures = {(f["home_club_id"], f["away_club_id"]): f
                    for f in store.list_fixtures(DEFAULT_WORLD_ID, DEFAULT_LEAGUE_ID)}
        # A later attribution can supersede a breakdown, never the result.
        latest_stats = {
            fid: (seq, kind, payload)
            for fid, seq, kind, payload in store.conn.execute(
                "SELECT aggregate_id, seq, type, payload_json FROM world_event WHERE world_id=? "
                "AND type IN ('league_stats_verified', 'league_reference_stats') ORDER BY seq",
                (DEFAULT_WORLD_ID,),
            )
        }
        for (home, away), row in schedule.items():
            code, week, kickoff, state, score = row[:5]
            events = row[5] if len(row) > 5 else None
            fx = fixtures.get((home, away))
            # A real final can coexist with an open human playing window.
            # Never move it across a takeover boundary on a stale refresh.
            # Matching finals may still supply missing player statistics.
            if fx and fx["real_home_goals"] is not None:
                if state != "final" or [fx["real_home_goals"], fx["real_away_goals"]] != score:
                    continue
                week, kickoff = fx["round"], fx["kickoff_utc"]
            if not week or not kickoff:
                # Keep the old slot for audit, but remove it from play and
                # deadline processing until the provider assigns a new one.
                if (fx and state == "scheduled" and fx["state"] in ("open", "scheduled")
                        and fx["real_home_goals"] is None):
                    store.conn.execute("UPDATE fixture SET state='postponed' WHERE id=?", (fx["id"],))
                    store.append_event(world_id=DEFAULT_WORLD_ID, event_type="fixture_postponed",
                                       aggregate_type="fixture", aggregate_id=fx["id"], caused_by=provider,
                                       payload={"fixture_id": fx["id"], "previous_kickoff_utc": fx["kickoff_utc"]})
                continue
            start, end = _playing_window_for_kickoff(kickoff)
            if not fx:
                fx = store.create_fixture(
                    fixture_id=_fixture_id(week, home, away), world_id=DEFAULT_WORLD_ID,
                    competition_id=DEFAULT_LEAGUE_ID, round_no=week,
                    home_club_id=home, away_club_id=away, kickoff_utc=kickoff,
                    window_open_utc=start, window_close_utc=end,
                    result_source=store.compute_advance_result_source(
                        DEFAULT_WORLD_ID, home, away, league_round=week,
                    ),
                    caused_by=provider,
                )
            fid = fx["id"]
            # Match by the ordered club pair. Preserve IDs when a date or round moves.
            postponed = fx["state"] == "postponed"
            moved = (fx["kickoff_utc"], fx["round"]) != (kickoff, week)
            if postponed or (fx["state"] in ("open", "scheduled") and moved):
                if postponed:
                    fx["state"] = "open"
                store.conn.execute(
                    "UPDATE fixture SET kickoff_utc=?, round=?, window_open_utc=?, window_close_utc=?, state=? WHERE id=?",
                    (kickoff, week, start, end, fx["state"], fid),
                )
                store.append_event(world_id=DEFAULT_WORLD_ID, event_type="fixture_rescheduled",
                                   aggregate_type="fixture", aggregate_id=fid, caused_by=provider,
                                   payload={"fixture_id": fid, "round": week, "kickoff_utc": kickoff})
                if (postponed or fx["round"] != week) and fx["result_source"] != "admin":
                    source = store.compute_advance_result_source(DEFAULT_WORLD_ID, home, away, league_round=week)
                    if source != fx["result_source"]:
                        store.conn.execute("UPDATE fixture SET result_source=? WHERE id=?", (source, fid))
                        store.append_event(world_id=DEFAULT_WORLD_ID, event_type="result_source_assigned",
                                           aggregate_type="fixture", aggregate_id=fid, caused_by=provider,
                                           payload={"fixture_id": fid, "result_source": source})
                        fx["result_source"] = source
            if state != "final":
                if (score is not None or state == "pending") and fx["real_home_goals"] is None:
                    ongoing[fid] = {"state": state, "score": score}
                continue
            if fx["real_home_goals"] is None:
                store.conn.execute("UPDATE fixture SET real_home_goals=?, real_away_goals=? WHERE id=?",
                                   (*score, fid))
                store.append_event(
                    world_id=DEFAULT_WORLD_ID, event_type="real_result_recorded",
                    aggregate_type="fixture", aggregate_id=fid, caused_by=provider,
                    payload={"fixture_id": fid, "provider_code": code, "stage": "league",
                             "home_club_id": home, "away_club_id": away, "real_reference_score": score},
                )
            # Only open, unrepresented matches can contribute to parallel points.
            # A human fixture retains the reference score for comparison only.
            if fx["state"] in ("open", "scheduled") and fx["result_source"] == "imported":
                gate.submit_fixture_result_import(world_id=DEFAULT_WORLD_ID, fixture_id=fid,
                                                  home_goals=score[0], away_goals=score[1], provider=provider)
                fx = store.get_fixture(fid)
            if events is None:
                continue
            # Only a matching import can replace career attributions. Keep the
            # real breakdown for human fixtures independent of any played score.
            imported = (fx["accepted_source"] == "imported"
                        and [fx["accepted_home_goals"], fx["accepted_away_goals"]] == score)
            kind = "league_stats_verified" if imported else "league_reference_stats"
            supersedes = None
            if fid in latest_stats:
                seq, prior_kind, prior_payload = latest_stats[fid]
                prior = json.loads(prior_payload)["events"]
                previous = tuple((item["event_type"], item["footballer_id"]) for item in prior)
                # Mirrors can lag behind official corrections. Keep the saved
                # credit even if a reference is now eligible for import.
                if provider != "FPL":
                    events = previous
                if previous == events and (prior_kind == kind or not imported):
                    continue
                supersedes = seq
            payload = {"fixture_id": fid, "events": [
                {"event_type": kind, "footballer_id": player} for kind, player in events
            ]}
            if imported:
                payload["result_seq"] = fx["accepted_event_seq"]
            store.append_event(
                world_id=DEFAULT_WORLD_ID,
                event_type=kind, supersedes_seq=supersedes,
                aggregate_type="fixture", aggregate_id=fid, caused_by=provider, payload=payload,
            )
    return ongoing


class SeasonSync:
    """Limit refreshes per host. Keep network waits outside SQLite transactions."""

    def __init__(self):
        self.lock = threading.Lock()
        self.next_check = 0.0
        self.status = {"available": False}

    def refresh(self, store, catalogue):
        with self.lock:
            if time.monotonic() < self.next_check:
                return self.status
            try:
                provider, schedule = fetch_schedule()
                # The HTTP host shares its main connection across requests.
                # Use a private transaction so another request cannot commit part of a feed.
                db = nullcontext(store) if store.db_path == ":memory:" else closing(WorldLedgerStore(store.db_path))
                with db as writer:
                    ongoing = apply_schedule(writer, catalogue, provider, schedule)
                self.status = {"available": True, "provider": provider, "checked": utc_now_iso(),
                               "ongoing": ongoing, "coverage": len(schedule)}
            except (OSError, HTTPException, ValueError, KeyError, TypeError) as exc:
                log.warning("Premier League refresh unavailable: %s", exc)
                self.status = {"available": False}
            self.next_check = time.monotonic() + 60
            return self.status
