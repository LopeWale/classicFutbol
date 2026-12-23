"""Durable storage for the small shared SQLite world on stateless hosts.

Use one versioned PostgreSQL row per deployment. A request works on its own
SQLite database. No remote transaction stays open during feed I/O or replay.
"""
from __future__ import annotations

from contextvars import ContextVar
from typing import Any

import psycopg
from psycopg.types.json import Jsonb

from psfc_host.ledger.store import WorldLedgerStore


class RequestServices:
    def __init__(self):
        self.current = ContextVar[dict[str, Any]]("world_services")

    def __getitem__(self, key):
        return self.current.get()[key]

    def __setitem__(self, key, value):
        self.current.get()[key] = value


class WorldSnapshots:
    def __init__(self, url: str, name: str):
        self.url = url
        self.name = name
        self.ready = False

    def load(self, seed: bytes) -> tuple[int, WorldLedgerStore, dict | None]:
        with psycopg.connect(self.url, connect_timeout=5) as db:
            if not self.ready:
                # Serialise initial table creation across concurrent cold starts.
                db.execute("SELECT pg_advisory_xact_lock(70681848)")
                db.execute("""CREATE TABLE IF NOT EXISTS psfc_world_snapshot (
                    name text PRIMARY KEY, revision bigint NOT NULL, payload bytea NOT NULL
                )""")
                db.execute("""INSERT INTO psfc_world_snapshot VALUES (%s, 1, %s)
                    ON CONFLICT (name) DO NOTHING""", (self.name, seed))
                db.execute("""CREATE TABLE IF NOT EXISTS psfc_live_feed (
                    name text PRIMARY KEY REFERENCES psfc_world_snapshot(name) ON DELETE CASCADE,
                    expires timestamptz NOT NULL, status jsonb NOT NULL
                )""")
            # A single statement reads both from the same committed snapshot.
            row = db.execute("""SELECT w.revision, w.payload, f.status FROM psfc_world_snapshot w
                LEFT JOIN psfc_live_feed f ON f.name=w.name AND f.expires > now()
                WHERE w.name=%s""", (self.name,)).fetchone()
        if not row:
            raise RuntimeError("Missing season snapshot")
        self.ready = True
        store = WorldLedgerStore()
        store.conn.deserialize(row[1])
        return row[0], store, row[2]

    def save(self, revision: int, store: WorldLedgerStore, feed: dict | None = None) -> bool:
        if store.conn.in_transaction:
            raise RuntimeError("Uncommitted world changes")
        with psycopg.connect(self.url, connect_timeout=5) as db:
            if store.conn.total_changes or feed is None:
                changed = db.execute("""UPDATE psfc_world_snapshot SET revision=revision+1, payload=%s
                    WHERE name=%s AND revision=%s""", (store.conn.serialize(), self.name, revision))
                if not changed.rowcount:
                    return False
            else:
                # A score check alone must not invalidate an in-flight match save.
                row = db.execute("""SELECT revision FROM psfc_world_snapshot
                    WHERE name=%s FOR UPDATE""", (self.name,)).fetchone()
                if not row or row[0] != revision:
                    return False
            if feed is not None:
                db.execute("""INSERT INTO psfc_live_feed VALUES (%s, now()+interval '60 seconds', %s)
                    ON CONFLICT (name) DO UPDATE SET expires=excluded.expires, status=excluded.status
                    WHERE psfc_live_feed.expires <= now() OR %s""",
                    (self.name, Jsonb(feed), bool(store.conn.total_changes)))
            return True
