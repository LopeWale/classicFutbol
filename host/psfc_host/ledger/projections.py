"""Pure derived projections from the append-only `world_event` log.

Standings, knockout brackets, and footballer statistics (`inherited`, `earned`, `combined`)
are NEVER mutated directly or overwritten by external season totals. Corrections
(`result_corrected` with `supersedes_seq`) replace superseded events during projection
rebuilds without double-counting.
"""

from __future__ import annotations

from typing import Any


RESULT_EVENT_TYPES = {
    "result_accepted",
    "imported_result_accepted",
    "generated_result_accepted",
    "result_corrected",
}

MATCH_STAT_EVENT_TYPES = {
    "match_events_recorded",
    "imported_match_events_recorded",
}


def _normalize_event_kind(raw: str) -> str:
    return raw.strip().lower().replace("_", "").replace("-", "")


def _resolve_active_fixture_outcomes(events: list[dict[str, Any]]) -> dict[str, dict[str, Any]]:
    """Replay the event log in `seq` order, applying `supersedes_seq` corrections cleanly."""
    superseded_seqs: set[int] = {
        int(ev["supersedes_seq"])
        for ev in events
        if ev.get("supersedes_seq") is not None
    }

    fixtures_meta: dict[str, dict[str, Any]] = {}
    outcomes: dict[str, dict[str, Any]] = {}

    for ev in events:
        seq = int(ev["seq"])
        etype = ev["type"]
        payload = ev["payload"]

        if etype == "fixture_created":
            fid = payload["fixture_id"]
            fixtures_meta[fid] = {
                "fixture_id": fid,
                "competition_id": payload.get("competition_id"),
                "stage": payload.get("stage", "league"),
                "round": payload.get("round", 1),
                "home_club_id": payload["home_club_id"],
                "away_club_id": payload["away_club_id"],
                "real_reference_score": payload.get("real_reference_score"),
            }
            continue

        if seq in superseded_seqs:
            continue

        if etype in RESULT_EVENT_TYPES:
            fid = payload["fixture_id"]
            meta = fixtures_meta.get(fid, {})
            source = payload.get("source") or (
                "imported"
                if etype == "imported_result_accepted"
                else ("generated" if etype == "generated_result_accepted" else "played_vs_cpu")
            )
            outcomes[fid] = {
                "seq": seq,
                "fixture_id": fid,
                "competition_id": payload.get("competition_id") or meta.get("competition_id"),
                "stage": payload.get("stage") or meta.get("stage", "league"),
                "home_club_id": payload.get("home_club_id") or meta.get("home_club_id"),
                "away_club_id": payload.get("away_club_id") or meta.get("away_club_id"),
                "home_goals": int(payload["home_goals"]),
                "away_goals": int(payload["away_goals"]),
                "went_to_extra_time": bool(payload.get("went_to_extra_time", False)),
                "shootout_score": payload.get("shootout_score"),
                "source": source,
                "events": list(payload.get("events", [])),
            }
        elif etype == "league_stats_verified":
            cur = outcomes.get(payload["fixture_id"])
            if cur and cur["source"] == "imported" and cur["seq"] == payload["result_seq"]:
                cur["events"] = payload["events"]
                cur["verified"] = True
        elif etype in MATCH_STAT_EVENT_TYPES:
            fid = payload["fixture_id"]
            cur = outcomes.get(fid)
            if cur is not None and (cur["seq"] > seq or cur.get("verified")):
                continue
            if cur is not None:
                cur["events"] = list(payload.get("events", []))

    return outcomes


def project_standings(
    events: list[dict[str, Any]],
    clubs: dict[str, dict[str, Any]],
    represented_club_ids: set[str] | None = None,
) -> dict[str, Any]:
    """Rebuild Parallel Season league standings + Real-World reference standings from `world_event`."""
    rep = represented_club_ids or set()
    outcomes = _resolve_active_fixture_outcomes(events)

    table: dict[str, dict[str, Any]] = {}
    real: dict[str, dict[str, Any]] = {}

    for cid, cinfo in clubs.items():
        table[cid] = {
            "club_id": cid,
            "club_name": cinfo["name"],
            "short_name": cinfo["short_name"],
            "primary_color": cinfo["primary_color"],
            "represented": cid in rep,
            "played": 0,
            "won": 0,
            "drawn": 0,
            "lost": 0,
            "gf": 0,
            "ga": 0,
            "gd": 0,
            "points": 0,
            "inherited_points": 0,
            "earned_points": 0,
            "form": [],
        }

        real[cid] = {key: table[cid][key] for key in (
            "club_id", "club_name", "played", "won", "drawn", "lost", "gf", "ga", "gd", "points"
        )}

    def add_score(row, scored, conceded):
        result = "won" if scored > conceded else "lost" if scored < conceded else "drawn"
        points = 3 if scored > conceded else 0 if scored < conceded else 1
        row["played"] += 1
        row["gf"] += scored
        row["ga"] += conceded
        row["gd"] += scored - conceded
        row[result] += 1
        row["points"] += points
        return points, result[0].upper()

    # Form follows the fixture calendar even when results arrive late or
    # a correction supersedes an older score at the end of the ledger.
    kickoffs = {}
    # Each reference score is recorded once, either at creation or after full time.
    for ev in events:
        if ev["type"] in ("fixture_created", "fixture_rescheduled"):
            fixture = ev["payload"]
            kickoffs[fixture["fixture_id"]] = fixture.get("kickoff_utc") or ""
        if ev["type"] in ("fixture_created", "real_result_recorded"):
            pl = ev["payload"]
            if pl.get("stage", "league") != "league":
                continue
            ref = pl.get("real_reference_score")
            if ref and len(ref) == 2 and ref[0] is not None and ref[1] is not None:
                hg, ag = int(ref[0]), int(ref[1])
                hc, ac = pl["home_club_id"], pl["away_club_id"]
                if hc in real and ac in real:
                    add_score(real[hc], hg, ag)
                    add_score(real[ac], ag, hg)

    # Accumulate Parallel Season league outcomes
    league_outcomes = [o for o in outcomes.values() if o.get("stage", "league") == "league"]
    league_outcomes.sort(key=lambda out: kickoffs.get(out["fixture_id"], ""))
    for out in league_outcomes:
        hc = out["home_club_id"]
        ac = out["away_club_id"]
        if hc not in table or ac not in table:
            continue
        hg = out["home_goals"]
        ag = out["away_goals"]
        bucket = "inherited_points" if out["source"] == "imported" else "earned_points"
        for row, scored, conceded in ((table[hc], hg, ag), (table[ac], ag, hg)):
            points, result = add_score(row, scored, conceded)
            row[bucket] += points
            row["form"].append(result)

    def rank(row):
        return -row["points"], -row["gd"], -row["gf"], row["club_name"]

    # Current league positions from confirmed scores. Alphabetical order
    # only controls display when all three sporting criteria are tied.
    references = sorted(real.values(), key=rank)
    for idx, row in enumerate(references):
        tied = idx and rank(row)[:3] == rank(references[idx-1])[:3]
        row["position"] = references[idx-1]["position"] if tied else idx + 1

    rows = list(table.values())
    for r in rows:
        r["form"] = r["form"][-5:]
        r["real_reference_points"] = real[r["club_id"]]["points"]
        r["real_position"] = real[r["club_id"]]["position"]
        r["delta_vs_real"] = r["points"] - r["real_reference_points"]

    rows.sort(key=rank)
    for idx, r in enumerate(rows, start=1):
        r["position"] = idx

    return {
        "standings": rows,
        "real_standings": references,
        "accepted_fixture_count": len(league_outcomes),
    }


def _empty_stat_bucket() -> dict[str, int]:
    return {
        "goals": 0,
        "assists": 0,
        "shots": 0,
        "saves": 0,
        "tackles": 0,
        "skill_moves": 0,
        "yellow_cards": 0,
        "red_cards": 0,
    }


def project_real_player_stats(
    events: list[dict[str, Any]], footballers: dict[str, dict[str, Any]],
) -> dict[str, Any]:
    """Only feed-confirmed Premier League breakdowns, once per fixture.

    A reference can later become an accepted import. Played results, demo
    attributions and parallel transfers must never determine these totals.
    """
    fixtures = {
        ev["aggregate_id"]: ev["payload"]["events"]
        for ev in events if ev["type"] in ("league_stats_verified", "league_reference_stats")
    }
    columns = {"Goal": "goals", "Assist": "assists", "Save": "saves",
               "YellowCard": "yellow_cards", "RedCard": "red_cards"}
    players = {}
    for breakdown in fixtures.values():
        for item in breakdown:
            fid = item["footballer_id"]
            if fid not in footballers or item["event_type"] not in columns:
                continue
            if fid not in players:
                players[fid] = {"footballer_id": fid, "name": footballers[fid]["name"],
                                **dict.fromkeys(columns.values(), 0)}
            players[fid][columns[item["event_type"]]] += 1
    rows = sorted(players.values(), key=lambda p: (-p["goals"], -p["assists"], -p["saves"], p["name"]))
    return {"fixtures": len(fixtures), "players": rows}


def project_player_stats(
    events: list[dict[str, Any]],
    footballers: dict[str, dict[str, Any]],
    historical_footballers: dict[str, dict[str, Any]] | None = None,
) -> list[dict[str, Any]]:
    """Project `inherited`, `earned`, and `combined` footballer statistics strictly from match events."""
    outcomes = _resolve_active_fixture_outcomes(events)
    stats_by_player: dict[str, dict[str, Any]] = {}
    lookup = {**(historical_footballers or {}), **footballers}

    def _ensure_player(fid: str) -> dict[str, Any]:
        if fid not in stats_by_player:
            meta = lookup.get(
                fid,
                {
                    "footballer_id": fid,
                    "name": fid,
                    "club_id": "unknown",
                    "club_short": "UNK",
                    "shirt_number": 0,
                    "role": "Outfield",
                },
            )
            stats_by_player[fid] = {
                **meta,
                "inherited": _empty_stat_bucket(),
                "earned": _empty_stat_bucket(),
                "combined": _empty_stat_bucket(),
            }
        return stats_by_player[fid]

    for fid in footballers:
        _ensure_player(fid)

    for out in outcomes.values():
        bucket_key = "inherited" if out["source"] == "imported" else "earned"
        for mev in out["events"]:
            norm = _normalize_event_kind(str(mev.get("event_type") or mev.get("type") or ""))
            fid = mev.get("footballer_id")
            assist_id = mev.get("assist_footballer_id")

            if fid:
                p_entry = _ensure_player(fid)
                b = p_entry[bucket_key]
                if norm == "goal":
                    b["goals"] += 1
                    b["shots"] += 1
                elif norm == "assist":
                    b["assists"] += 1
                elif norm == "shot":
                    b["shots"] += 1
                elif norm == "save":
                    b["saves"] += 1
                elif norm == "tackle":
                    b["tackles"] += 1
                elif norm == "skillmove":
                    b["skill_moves"] += 1
                elif norm == "yellowcard":
                    b["yellow_cards"] += 1
                elif norm == "redcard":
                    b["red_cards"] += 1

            if norm == "goal" and assist_id:
                a_entry = _ensure_player(assist_id)
                a_entry[bucket_key]["assists"] += 1

    result_list: list[dict[str, Any]] = []
    for entry in stats_by_player.values():
        inh = entry["inherited"]
        ear = entry["earned"]
        comb = entry["combined"]
        for k in comb:
            comb[k] = inh[k] + ear[k]
        result_list.append(entry)

    result_list.sort(
        key=lambda r: (
            -r["combined"]["goals"],
            -r["combined"]["assists"],
            -r["combined"]["saves"],
            r["name"],
        )
    )
    return result_list
