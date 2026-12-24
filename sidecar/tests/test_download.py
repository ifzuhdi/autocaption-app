"""The model download: each file fetched as .part, checked against its SHA-256, then renamed."""
import hashlib
import http.server
import json
import os
import subprocess
import sys
import threading
import time

import pytest

HERE = os.path.dirname(__file__)
SCRIPT = os.path.join(HERE, "..", "download.py")


class Server:
    """Serves `files` under /<repository>/resolve/<commit>/<file>, with byte ranges. Each of the
    other maps gives, per path, how many of its first answers go wrong: `damage` changes one byte,
    `drop` closes the connection halfway, `busy` answers 429 Too Many Requests. With `signed`, a
    path redirects to a one-time link that has expired once used, like the real file host's."""

    def __init__(self, files, damage=None, drop=None, busy=None, signed=False, slow=False, silent=False):
        self.files, self.damage, self.drop, self.busy = files, dict(damage or {}), dict(drop or {}), dict(busy or {})
        self.silent, self.signed, self.slow, self.asked, self.ranges, self.times, self.used = silent, signed, slow, [], [], [], set()
        server = self

        def take(counts, path):
            if counts.get(path, 0) > 0:
                counts[path] -= 1
                return True
            return False

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                server.asked.append(self.path)
                server.times.append(time.monotonic())
                if server.silent:  # a network that went away without a word
                    time.sleep(120)
                    return
                path = self.path
                if path.startswith("/signed/"):
                    token, path = path[len("/signed/"):].split("/", 1)
                    path = "/" + path
                    if token in server.used:
                        self.send_error(403, "Request has expired")
                        return
                    server.used.add(token)
                elif server.signed:
                    self.send_response(302)
                    self.send_header("Location", f"/signed/{len(server.asked)}{path}")
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                body = server.files.get(path)
                if body is None:
                    self.send_error(404)
                    return
                if take(server.busy, path):
                    self.send_response(429)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                if take(server.damage, path):
                    body = bytes([body[0] ^ 1]) + body[1:]
                start = int(self.headers["Range"][len("bytes="):].rstrip("-")) if self.headers.get("Range") else 0
                server.ranges.append(start)
                if start:
                    self.send_response(206)
                    self.send_header("Content-Range", f"bytes {start}-{len(body) - 1}/{len(body)}")
                else:
                    self.send_response(200)
                self.send_header("Content-Length", str(len(body) - start))
                self.end_headers()
                if take(server.drop, path):
                    self.wfile.write(body[start : start + (len(body) - start) // 2])
                    self.wfile.flush()
                    self.connection.shutdown(2)
                    return
                if server.slow:
                    for i in range(start, len(body), 10_000):
                        self.wfile.write(body[i : i + 10_000])
                        time.sleep(0.05)
                    return
                self.wfile.write(body[start:])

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


def start(tmp_path, rows, source):
    listing = tmp_path / "models.json"
    listing.write_text(json.dumps(rows))
    return subprocess.Popen([sys.executable, SCRIPT, "--to", str(tmp_path / "models"), "--source", source, "--list", str(listing)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")


def download(tmp_path, rows, source):
    out, _ = (p := start(tmp_path, rows, source)).communicate()
    return [json.loads(line) for line in out.splitlines()], p.returncode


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


def test_no_connection_says_so_within_30_seconds(tmp_path):
    rows, _ = pinned(CONTENTS)
    began = time.monotonic()
    events, code = download(tmp_path, rows, "http://127.0.0.1:9")
    assert code == 1 and events[-1]["type"] == "error" and "internet" in events[-1]["message"]
    assert time.monotonic() - began < 30


def test_a_network_gone_silent_says_so_within_30_seconds(tmp_path):
    rows, served = pinned(CONTENTS)
    began = time.monotonic()
    events, code = download(tmp_path, rows, Server(served, silent=True).url)
    assert code == 1 and "internet" in events[-1]["message"]
    assert time.monotonic() - began < 30


MODEL = "/test/large-v3/resolve/abc/model.bin"


def half_saved(tmp_path, body):
    (tmp_path / "models/large-v3").mkdir(parents=True)
    (tmp_path / "models/large-v3/model.bin.part").write_bytes(body)


def test_a_saved_part_is_continued_not_started_over(tmp_path):
    rows, served = pinned(CONTENTS)
    half_saved(tmp_path, CONTENTS["large-v3/model.bin"][:100_000])
    server = Server(served)
    events, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.ranges[0] == 100_000
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]
    first = next(e for e in events if e["type"] == "progress")
    assert first["fraction"] >= 100_000 / sum(map(len, CONTENTS.values())) - 0.001, "what was saved counts from the start"


def test_a_dropped_connection_continues_where_it_stopped(tmp_path):
    rows, served = pinned(CONTENTS)
    server = Server(served, drop={MODEL: 1})
    _, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.ranges[:2] == [0, 150_000]
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]


def test_an_expired_link_is_asked_for_again(tmp_path):
    rows, served = pinned(CONTENTS)
    server = Server(served, drop={MODEL: 1}, signed=True)
    _, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.asked.count(MODEL) == 2, server.asked
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]


def test_too_many_requests_waits_longer_each_time(tmp_path):
    rows, served = pinned(CONTENTS)
    server = Server(served, busy={MODEL: 3})
    _, code = download(tmp_path, rows, server.url)
    assert code == 0
    t = server.times
    assert t[2] - t[1] > t[1] - t[0] > 0.5 and t[3] - t[2] > t[2] - t[1]


def test_a_half_written_part_that_fails_its_check_is_fetched_whole(tmp_path):
    rows, served = pinned(CONTENTS)
    half_saved(tmp_path, os.urandom(100_000))
    server = Server(served)
    _, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.ranges[:2] == [100_000, 0]
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]


def test_a_part_longer_than_its_file_starts_over(tmp_path):
    rows, served = pinned(CONTENTS)
    half_saved(tmp_path, os.urandom(400_000))
    server = Server(served)
    _, code = download(tmp_path, rows, server.url)
    assert code == 0 and server.ranges[0] == 0
    assert (tmp_path / "models/large-v3/model.bin").read_bytes() == CONTENTS["large-v3/model.bin"]


def test_a_second_download_into_the_same_folder_is_turned_away(tmp_path):
    """Two app windows: the second is told, and the first finishes undamaged."""
    rows, served = pinned(CONTENTS)
    server = Server(served, slow=True)
    first = start(tmp_path, rows, server.url)
    while not (tmp_path / "models/large-v3/model.bin.part").exists():
        time.sleep(0.05)
    events, code = download(tmp_path, rows, server.url)
    assert code == 1 and "another" in events[-1]["message"]
    first.communicate()
    assert first.returncode == 0
    for name, body in CONTENTS.items():
        assert (tmp_path / "models" / name).read_bytes() == body


def test_the_pinned_models_are_the_eleven_files_of_large_v3_and_the_aligner():
    rows = json.load(open(os.path.join(HERE, "..", "models.json")))
    assert len(rows) == 11 and sum(r["bytes"] for r in rows) == 3_468_445_897
    assert {r["folder"] for r in rows} == {"large-v3", "wav2vec2-base-960h"}
