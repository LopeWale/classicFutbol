import io
import json
from http.client import IncompleteRead

import pytest

from psfc_host.ingest import club_crests as crests

ARS = {"name": "Arsenal", "short_name": "ARS", "code": 3}


@pytest.mark.parametrize("extra", [
    dict(ARS, code=99), dict(ARS, code=True), dict(ARS, code="../"),
    {"name": "Chelsea", "short_name": "CHE", "code": 3},
])
def test_ambiguous_or_invalid_feed_is_rejected(extra):
    with pytest.raises(ValueError):
        crests.team_codes([ARS, extra], crests.ClubCatalogue())


@pytest.mark.parametrize("failure", [TimeoutError(), IncompleteRead(b"partial")])
def test_refresh_ignores_reassigned_ids_and_survives_outage(monkeypatch, failure):
    now = 100
    code = 3
    calls = []

    def read(url, timeout):
        calls.append(url)
        if url == crests.SOURCES[0] or code is None:
            raise failure
        teams = [dict(ARS, id=15, code=code), dict(ARS, id=1, name="Another club", code=43)]
        return io.BytesIO(json.dumps({"teams": teams}).encode())

    monkeypatch.setattr(crests, "urlopen", read)
    monkeypatch.setattr(crests.time, "monotonic", lambda: now)
    cache = crests.ClubCrests()
    assert cache.get() == {"arsenal": 3}
    code = 999
    assert cache.get() == {"arsenal": 3}
    assert len(calls) == 2
    now += 86401
    assert cache.get() == {"arsenal": 999}
    code = None
    now += 86401
    assert cache.get() == {"arsenal": 999}
    assert len(calls) == 6
