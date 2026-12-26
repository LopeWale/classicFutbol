"""Run with CHROMIUM_PATH=/usr/bin/chromium .venv/bin/python tests/run_result_recovery.py from host/."""
import os
import socket
import subprocess
import threading
from pathlib import Path
from unittest.mock import patch

import uvicorn

os.environ["PSFC_DB_PATH"] = ":memory:"
from psfc_host.api.app import create_app


def main():
    # Keep this browser test isolated from the developer's real save.
    with socket.socket() as sock, patch("psfc_host.match.validator.utc_now_iso", return_value="2026-11-21T12:00:00Z"):
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
        server = uvicorn.Server(uvicorn.Config(create_app(db_path=":memory:"), log_level="warning"))
        thread = threading.Thread(target=server.run, kwargs={"sockets": [sock]})
        thread.start()
        try:
            script = Path(__file__).parents[1] / "psfc_host/web/static/tests/pace/result_recovery.cjs"
            subprocess.run(["node", script, str(port)], check=True, timeout=180)
        finally:
            server.should_exit = True
            thread.join()


if __name__ == "__main__":
    main()
