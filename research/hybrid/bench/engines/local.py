"""Serve the bench page and the model to a browser from this machine only.

Bound to the loopback interface; every path starts with a secret drawn for the session;
only the declared files exist. The page asks `next` for its orders and posts each `result`.
"""
import http.server
import ipaddress
import json
import pathlib
import queue
import secrets
import threading

from . import Unavailable

OK, FORBIDDEN, NOT_FOUND = 200, 403, 404
TYPES = {".html": "text/html", ".mjs": "text/javascript", ".js": "text/javascript",
         ".json": "application/json", ".wasm": "application/wasm"}
MAILBOX = ("next", "result")


def allowed(client, path, secret, names):
    """The declared name a request may read, or None. Only this machine, only with the secret."""
    if not ipaddress.ip_address(client).is_loopback:
        return None
    start, _, name = path.lstrip("/").partition("/")
    return name if secrets.compare_digest(start, secret) and name in names else None


class Local:
    """One session of the local server. Use it as a context: nothing listens afterwards."""

    def __init__(self, files, settings):
        missing = sorted(name for name, path in files.items() if not pathlib.Path(path).is_file())
        if missing:  # never fetched from elsewhere while a measure runs
            raise Unavailable("not on this machine: " + ", ".join(missing))
        self.files, self.settings = dict(files), settings
        self.secret = secrets.token_urlsafe(settings["secret_bytes"])
        self.orders, self.results = queue.Queue(), queue.Queue()
        self.server = http.server.ThreadingHTTPServer((settings["host"], 0), self.handler())
        self.url = f"http://{settings['host']}:{self.server.server_port}/{self.secret}/"

    def handler(self):
        local = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def answer(self, status, body=b"", kind="application/json"):
                self.send_response(status)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(body)

            def name(self):
                found = allowed(self.client_address[0], self.path, local.secret,
                                (*local.files, *MAILBOX))
                if found is None:
                    self.answer(NOT_FOUND)
                return found

            def do_GET(self):
                name = self.name()
                if name == "next":  # the page waits here for its next order
                    self.answer(OK, json.dumps(local.orders.get()).encode())
                elif name in local.files:
                    path = pathlib.Path(local.files[name])
                    self.send_response(OK)
                    self.send_header("Content-Type", TYPES.get(path.suffix, "application/octet-stream"))
                    self.send_header("Content-Length", str(path.stat().st_size))
                    self.end_headers()
                    with open(path, "rb") as source:
                        while piece := source.read(local.settings["chunk_bytes"]):
                            self.wfile.write(piece)
                elif name:
                    self.answer(NOT_FOUND)

            def do_POST(self):
                if self.name() != "result":
                    return
                local.results.put(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
                self.answer(OK, b"{}")

            def log_message(self, *arguments):
                pass

        return Handler

    def __enter__(self):
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return self

    def __exit__(self, *error):
        self.server.shutdown()
        self.server.server_close()
