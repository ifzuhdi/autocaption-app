"""The model download: each file fetched as .part, checked against its SHA-256, then renamed."""
import hashlib
import http.server
import json
import os
import subprocess
import sys
import threading

import pytest

HERE = os.path.dirname(__file__)
SCRIPT = os.path.join(HERE, "..", "download.py")


class Server:
    """Serves `files` under /<repository>/resolve/<commit>/<file>; `damage` maps a path to how
    many of its first answers have one byte changed."""

    def __init__(self, files, damage=None):
        self.files, self.damage, self.asked = files, dict(damage or {}), []
        server = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                server.asked.append(self.path)
                body = server.files.get(self.path)
                if body is None:
                    self.send_error(404)
                    return
                if server.damage.get(self.path, 0) > 0:
                    server.damage[self.path] -= 1
                    body = bytes([body[0] ^ 1]) + body[1:]
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=self.httpd.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{self.httpd.server_address[1]}"


def pinned(contents):
    """A model list for `contents` ({folder/file: bytes}), and what the server holds for it."""
    rows, served = [], {}
    for name, body in contents.items():
        folder, file = name.split("/")
        rows.append({"folder": folder, "repository": f"test/{folder}", "commit": "abc", "file": file, "bytes": len(body), "sha256": hashlib.sha256(body).hexdigest()})
        served[f"/test/{folder}/resolve/abc/{file}"] = body
    return rows, served


def download(tmp_path, rows, source):
    listing = tmp_path / "models.json"
    listing.write_text(json.dumps(rows))
    out = subprocess.run([sys.executable, SCRIPT, "--to", str(tmp_path / "models"), "--source", source, "--list", str(listing)], capture_output=True, text=True, encoding="utf-8")
    return [json.loads(line) for line in out.stdout.splitlines()], out.returncode


CONTENTS = {"large-v3/model.bin": os.urandom(300_000), "large-v3/config.json": b'{"a": 1}', "wav2vec2-base-960h/vocab.json": b'{"b": 2}'}


def test_every_file_is_checked_and_put_in_its_folder(tmp_path):
    rows, served = pinned(CONTENTS)
    events, code = download(tmp_path, rows, Server(served).url)
    assert code == 0 and events[-1]["type"] == "result"
    for name, body in CONTENTS.items():
        assert (tmp_path / "models" / name).read_bytes() == body
    assert not list((tmp_path / "models").rglob("*.part"))
    fractions = [e["fraction"] for e in events if e["type"] == "progress"]
    assert fractions == sorted(fractions) and fractions[-1] == 1


def test_a_file_with_one_changed_byte_is_fetched_again(tmp_path):
    rows, served = pinned(CONTENTS)
    damaged = "/test/large-v3/resolve/abc/model.bin"
    server = Server(served, damage={damaged: 1})
    events, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.asked.count(damaged) == 2
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]
    assert "damaged" in {e["stage"] for e in events if e["type"] == "progress"}


def test_a_file_already_there_whole_is_not_fetched_again(tmp_path):
    rows, served = pinned(CONTENTS)
    (tmp_path / "models/large-v3").mkdir(parents=True)
    (tmp_path / "models/large-v3/model.bin").write_bytes(CONTENTS["large-v3/model.bin"])
    server = Server(served)
    _, code = download(tmp_path, rows, server.url)
    assert code == 0 and "/test/large-v3/resolve/abc/model.bin" not in server.asked


def test_a_file_that_keeps_arriving_damaged_stops_with_a_message(tmp_path):
    rows, served = pinned(CONTENTS)
    server = Server(served, damage={"/test/large-v3/resolve/abc/config.json": 99})
    events, code = download(tmp_path, rows, server.url)
    assert code == 1 and events[-1]["type"] == "error" and "damaged" in events[-1]["message"]
    assert not (tmp_path / "models/large-v3/config.json").exists()


def test_no_connection_says_so(tmp_path):
    rows, _ = pinned(CONTENTS)
    events, code = download(tmp_path, rows, "http://127.0.0.1:9")
    assert code == 1 and events[-1]["type"] == "error" and "internet" in events[-1]["message"]


def test_the_pinned_models_are_the_eleven_files_of_large_v3_and_the_aligner():
    rows = json.load(open(os.path.join(HERE, "..", "models.json")))
    assert len(rows) == 11 and sum(r["bytes"] for r in rows) == 3_468_445_897
    assert {r["folder"] for r in rows} == {"large-v3", "wav2vec2-base-960h"}
