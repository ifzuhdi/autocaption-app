"""Downloads the pinned speech models into the models folder, one JSON line of progress at a time.
Each file arrives as <file>.part, is checked against its SHA-256, then renamed."""
import argparse
import hashlib
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = "https://huggingface.co"
TRIES = 3  # a file still damaged after this many downloads stops the download


def emit(kind, **fields):
    print(json.dumps({"type": kind, **fields}), flush=True)


class Damaged(Exception):
    pass


class Busy(Exception):
    """Another SubtitleIN window is downloading into the same folder."""


# Dropped connections and expired links are tried again, waiting 1, 2, 4 s..., until nothing has
# arrived for this long. With a 10 s read timeout, a lost connection is reported within 30 s.
PATIENCE = 20
TIMEOUT = {"connect": 10, "read": 10, "write": 10, "pool": 10}


def bear(calm, wait):
    """Waits before another try, or says it's time to give up."""
    if time.monotonic() - calm + wait > PATIENCE:
        return False
    time.sleep(wait)
    return True


def hold_lock(to):
    """Keeps a lock on the models folder while this process lives; Windows drops it if it dies."""
    import msvcrt

    os.makedirs(to, exist_ok=True)
    handle = open(os.path.join(to, ".download.lock"), "a")
    try:
        msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
    except OSError:
        raise Busy() from None
    return handle


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def saved(part, size):
    """Bytes of `part` worth continuing; a part longer than its file is thrown away."""
    try:
        have = os.path.getsize(part)
    except OSError:
        return 0
    if have > size:
        os.remove(part)
        return 0
    return have


def download(rows, to, source):
    import httpx2

    lock = hold_lock(to)
    total = sum(r["bytes"] for r in rows)
    parts = {id(r): os.path.join(to, r["folder"], r["file"] + ".part") for r in rows}
    done = sum(r["bytes"] if whole(to, r) else saved(parts[id(r)], r["bytes"]) for r in rows)
    started, fetched, stage = time.monotonic(), 0, "downloading"
    shown = -1.0

    def report(force=False):
        nonlocal shown
        fraction = min(max(done / total, 0.0), 1.0) if total else 1.0
        if force or fraction - shown >= 0.001:
            shown = fraction
            rate = fetched / max(time.monotonic() - started, 0.001)
            eta = (total - done) / rate if fetched > 1_000_000 else None
            emit("progress", stage=stage, fraction=round(fraction, 4), eta=eta and round(eta))

    report(force=True)
    with httpx2.Client(timeout=httpx2.Timeout(**TIMEOUT), follow_redirects=True) as client:
        for row in rows:
            if whole(to, row):
                continue
            target, part = os.path.join(to, row["folder"], row["file"]), parts[id(row)]
            os.makedirs(os.path.dirname(target), exist_ok=True)
            # The original link every time: the file host's own links expire.
            url = f"{source}/{row['repository']}/resolve/{row['commit']}/{row['file']}"
            damaged, busy, wait, calm = 0, 1, 1, time.monotonic()
            while True:
                have = saved(part, row["bytes"])
                try:
                    with client.stream("GET", url, headers={"Range": f"bytes={have}-"} if have else {}) as answer:
                        if answer.status_code == 429:
                            # Too many requests: wait longer each time, as long as the host asks.
                            time.sleep(float(answer.headers.get("Retry-After") or busy))
                            busy = min(busy * 2, 60)
                            calm = time.monotonic()
                            continue
                        answer.raise_for_status()
                        if have and answer.status_code != 206:  # the host sent the whole file instead
                            done -= have
                            have = 0
                        with open(part, "ab" if have else "wb") as out:
                            for block in answer.iter_bytes():  # as it arrives, so a drop keeps all of it
                                out.write(block)
                                done += len(block)
                                fetched += len(block)
                                calm, wait = time.monotonic(), 1
                                report()
                except (httpx2.TransportError, httpx2.HTTPStatusError) as error:
                    expired = isinstance(error, httpx2.HTTPStatusError) and error.response.status_code in (403, 410)
                    if not isinstance(error, httpx2.TransportError) and not expired:
                        raise
                    if not bear(calm, wait):
                        raise
                    wait *= 2
                    continue
                if os.path.getsize(part) < row["bytes"]:  # the connection ended early
                    if not bear(calm, wait):
                        raise httpx2.ReadError("the connection kept ending early")
                    wait *= 2
                    continue
                if sha256(part) == row["sha256"]:
                    os.replace(part, target)
                    break
                done -= os.path.getsize(part)
                os.remove(part)
                damaged += 1
                stage = "damaged"
                report(force=True)
                if damaged >= TRIES:
                    raise Damaged(row["file"])
            stage = "downloading"
    report(force=True)
    lock.close()


def whole(to, row):
    """Present with its exact size: what the app checks at launch, without hashing 3.5 GB."""
    try:
        return os.path.getsize(os.path.join(to, row["folder"], row["file"])) == row["bytes"]
    except OSError:
        return False


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--to", required=True)
    parser.add_argument("--source", default=SOURCE)
    parser.add_argument("--list", default=os.path.join(HERE, "models.json"))
    args = parser.parse_args()
    with open(args.list, encoding="utf-8") as f:
        rows = json.load(f)
    try:
        import httpx2

        download(rows, args.to, args.source.rstrip("/"))
        emit("result")
    except Busy:
        emit("error", message="The speech model is already downloading in another SubtitleIN window.", action="Wait for it there, then try again.")
        sys.exit(1)
    except Damaged as error:
        emit("error", message=f"A speech model file kept arriving damaged ({error}).", action="Try again later.")
        sys.exit(1)
    except httpx2.TransportError:
        emit("error", message="No internet connection.", action="Connect to the internet, then try again.")
        sys.exit(1)
    except httpx2.HTTPStatusError as error:
        if error.response.status_code in (403, 410):
            emit("error", message="The download link has expired.", action="Try again.")
        else:
            emit("error", message=f"The download server answered {error.response.status_code}.", action="Try again later.")
        sys.exit(1)
    except OSError as error:
        emit("error", message=f"A model file couldn't be saved ({error.strerror}).", action="Check that the disk isn't full, then try again.")
        sys.exit(1)


if __name__ == "__main__":
    main()
