"""Replay the compact browser log on hosts without a native psfc-replay executable."""
import json
import struct
import time
from functools import lru_cache
from pathlib import Path

import wasmtime

MODULE = Path(__file__).resolve().parents[1] / "web/static/wasm/psfc_wasm.wasm"
PAIR = struct.Struct("<bbbbIbbbbI")


@lru_cache(maxsize=1)
def _compiled():
    engine = wasmtime.Engine()
    return engine, wasmtime.Module.from_file(engine, str(MODULE))


def verify(snapshot, log):
    # Only the server's game code and frozen snapshot are loaded. Each request
    # gets fresh linear memory and a fresh simulation, even on a warm worker.
    raw = log.get("frames_hex")
    if not isinstance(raw, str) or len(raw) % 32 or len(raw) > 120_000 * 32:
        raise ValueError("Expected a compact input log with at most 120000 frames")
    frames = bytes.fromhex(raw)
    if len(frames) * 2 != len(raw):
        raise ValueError("Invalid input log encoding")
    expected = {}
    for cp in log.get("hash_checkpoints", []):
        tick = cp.get("tick")
        if type(tick) is not int or tick <= 0 or tick % 60 or tick in expected:
            raise ValueError("Invalid checkpoint tick")
        expected[tick] = str(cp.get("hash_hex")).lower().removeprefix("0x")

    engine, module = _compiled()
    with wasmtime.Store(engine) as store:
        fn = wasmtime.Instance(store, module, []).exports(store)
        memory = fn["memory"]

        def output(name):
            fn[name](store)
            ptr = fn["wasm_output_ptr"](store)
            return memory.read(store, ptr, ptr + fn["wasm_output_len"](store))

        data = json.dumps(snapshot).encode()
        memory.write(store, data, fn["wasm_prepare_input_buf"](store, len(data)))
        if not fn["sim_init_from_snapshot_json"](store):
            raise ValueError("Invalid frozen snapshot")
        start = time.monotonic()
        step = fn["sim_tick"]
        for i, pair in enumerate(PAIR.iter_unpack(frames), 1):
            tick = step(store, *pair)
            if tick != i:
                raise ValueError("Input extends beyond full time")
            if tick in expected and output("sim_state_hash_hex").decode() != expected.pop(tick):
                raise ValueError(f"State hash mismatch at tick {tick}")
            if i % 60 == 0 and time.monotonic() - start > 30:
                raise TimeoutError("Replay time limit exceeded")
        report = json.loads(output("sim_export_summary_json"))
        claimed = log.get("claimed_final_hash_hex")
        if expected or (claimed and report["final_hash_hex"] != claimed.lower().removeprefix("0x")):
            raise ValueError("State hash mismatch")
        poss = report["possession_ticks"]
        report.update(
            hash_verified=True, ticks_simulated=report["tick"],
            home_goals=report["score"][0], away_goals=report["score"][1],
            possession_home_pct=100 * poss[0] // max(1, sum(poss)),
            elapsed_ms=int((time.monotonic() - start) * 1000),
        )
        return report
