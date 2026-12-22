"""Durable storage for the small shared SQLite world on stateless hosts.

Use one versioned PostgreSQL row per deployment. A request works on its own
SQLite database. No remote transaction stays open during feed I/O or replay.
"""
from __future__ import annotations

from contextvars import ContextVar
from typing import Any

import psycopg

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

    def load(self, seed: bytes) -> tuple[int, WorldLedgerStore]:
        with psycopg.connect(self.url, connect_timeout=5) as db:
            if not self.ready:
                # Serialise initial table creation across concurrent cold starts.
                db.execute("SELECT pg_advisory_xact_lock(70681848)")
                db.execute("""CREATE TABLE IF NOT EXISTS psfc_world_snapshot (
                    name text PRIMARY KEY, revision bigint NOT NULL, payload bytea NOT NULL
                )""")
                db.execute("""INSERT INTO psfc_world_snapshot VALUES (%s, 1, %s)
                    ON CONFLICT (name) DO NOTHING""", (self.name, seed))
            row = db.execute("SELECT revision, payload FROM psfc_world_snapshot WHERE name=%s",
                             (self.name,)).fetchone()
        if not row:
            raise RuntimeError("Missing season snapshot")
        self.ready = True
        store = WorldLedgerStore()
        store.conn.deserialize(row[1])
        return row[0], store

    def save(self, revision: int, store: WorldLedgerStore) -> bool:
        if store.conn.in_transaction:
            raise RuntimeError("Uncommitted world changes")
        with psycopg.connect(self.url, connect_timeout=5) as db:
            changed = db.execute("""UPDATE psfc_world_snapshot SET revision=revision+1, payload=%s
                WHERE name=%s AND revision=%s""", (store.conn.serialize(), self.name, revision))
            return changed.rowcount == 1
