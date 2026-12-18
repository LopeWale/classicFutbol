"""How the browser client is delivered: a new release must never run against script files a
browser kept from an earlier one, and unchanged files should not be downloaded again."""

from __future__ import annotations

import re

from fastapi.testclient import TestClient

from psfc_host.api import app as app_module
from psfc_host.api.app import create_app


def _client() -> TestClient:
    return TestClient(create_app(db_path=":memory:", seed_demo=True), follow_redirects=False)


def test_index_is_never_cached_and_points_at_build_stamped_files() -> None:
    client = _client()
    build = client.get("/api/build").json()["build"]
    assert re.fullmatch(r"[0-9a-f]{10}", build)
    res = client.get("/")
    assert res.status_code == 200
    assert res.headers["cache-control"] == "no-store"
    html = res.text
    assert f'<meta name="psfc-build" content="{build}" />' in html
    assert f'src="/static/b/{build}/app.js"' in html
    assert f'href="/static/b/{build}/styles.css"' in html
    # No script or stylesheet is left on a URL a browser could keep across releases.
    assert 'src="/static/app.js"' not in html
    assert 'href="/static/styles.css"' not in html


def test_build_stamped_files_are_cached_for_good_and_plain_urls_are_revalidated() -> None:
    client = _client()
    build = client.get("/api/build").json()["build"]
    for path in (
        "app.js", "engine3d.js", "footballer_body.js", "software_broadcast.js",
        "control_profile.js", "styles.css", "vendor/three.module.js",
    ):
        stamped = client.get(f"/static/b/{build}/{path}")
        assert stamped.status_code == 200, path
        assert stamped.headers["cache-control"] == "public, max-age=31536000, immutable", path
        plain = client.get(f"/static/{path}")
        assert plain.status_code == 200, path
        assert plain.headers["cache-control"] == "no-cache", path
        assert plain.content == stamped.content, path
    wasm = client.get(f"/wasm/b/{build}/psfc_wasm.wasm")
    assert wasm.status_code == 200
    assert wasm.headers["cache-control"] == "public, max-age=31536000, immutable"
    assert client.get("/wasm/psfc_wasm.wasm").headers["cache-control"] == "no-cache"


def test_a_previous_builds_url_is_sent_to_the_current_file_not_cached_for_good() -> None:
    client = _client()
    res = client.get("/static/b/0000000000/app.js")
    assert res.status_code == 307
    assert res.headers["location"] == "/static/app.js"
    old_wasm = client.get("/wasm/b/0000000000/psfc_wasm.wasm")
    assert old_wasm.status_code == 200
    assert old_wasm.headers["cache-control"] == "no-cache"


def test_build_id_changes_when_any_client_file_changes(tmp_path, monkeypatch) -> None:
    web = tmp_path / "web"
    static = web / "static"
    (static / "wasm").mkdir(parents=True)
    (web / "index.html").write_text("<html><head></head></html>")
    (static / "app.js").write_text("export const a = 1;")
    (static / "styles.css").write_text("body{}")
    (static / "wasm" / "psfc_wasm.wasm").write_bytes(b"\0asm one")
    monkeypatch.setattr(app_module, "WEB_DIR", web)
    monkeypatch.setattr(app_module, "STATIC_DIR", static)
    first = app_module.compute_web_build_id()
    assert app_module.compute_web_build_id() == first
    seen = {first}
    for target, content in (
        (static / "app.js", "export const a = 2;"),
        (static / "styles.css", "body{margin:0}"),
        (static / "wasm" / "psfc_wasm.wasm", b"\0asm two"),
        (web / "index.html", "<html><head></head><body></body></html>"),
    ):
        if isinstance(content, bytes):
            target.write_bytes(content)
        else:
            target.write_text(content)
        seen.add(app_module.compute_web_build_id())
    assert len(seen) == 5
