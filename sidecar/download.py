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


def fetch(client, url, part, expected, on_bytes):
    """Writes `url` to `part`; returns whether its SHA-256 is the expected one."""
    digest = hashlib.sha256()
    with client.stream("GET", url, follow_redirects=True) as answer:
        answer.raise_for_status()
        with open(part, "wb") as out:
            for block in answer.iter_bytes(1 << 20):
                out.write(block)
                digest.update(block)
                on_bytes(len(block))
    return digest.hexdigest() == expected


def download(rows, to, source):
    import httpx2

    total = sum(r["bytes"] for r in rows)
    done = sum(r["bytes"] for r in rows if whole(to, r))
    started, fetched, stage = time.monotonic(), 0, "downloading"
    shown = -1.0

    def report(force=False):
        nonlocal shown
        fraction = done / total if total else 1.0
        if force or fraction - shown >= 0.001:
            shown = fraction
            rate = fetched / max(time.monotonic() - started, 0.001)
            eta = (total - done) / rate if fetched > 1_000_000 else None
            emit("progress", stage=stage, fraction=round(fraction, 4), eta=eta and round(eta))

    def on_bytes(n):
        nonlocal done, fetched
        done += n
        fetched += n
        report()

    report(force=True)
    with httpx2.Client(timeout=30) as client:
        for row in rows:
            if whole(to, row):
                continue
            target = os.path.join(to, row["folder"], row["file"])
            os.makedirs(os.path.dirname(target), exist_ok=True)
            url = f"{source}/{row['repository']}/resolve/{row['commit']}/{row['file']}"
            for attempt in range(TRIES):
                if fetch(client, url, target + ".part", row["sha256"], on_bytes):
                    os.replace(target + ".part", target)
                    break
                os.remove(target + ".part")
                done -= row["bytes"]
                stage = "damaged"
                report(force=True)
            else:
                raise Damaged(row["file"])
    report(force=True)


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
    except Damaged as error:
        emit("error", message=f"A speech model file kept arriving damaged ({error}).", action="Try again later.")
        sys.exit(1)
    except (httpx2.ConnectError, httpx2.TimeoutException, httpx2.NetworkError):
        emit("error", message="No internet connection.", action="Connect to the internet, then try again.")
        sys.exit(1)
    except httpx2.HTTPStatusError as error:
        emit("error", message=f"The download server answered {error.response.status_code}.", action="Try again later.")
        sys.exit(1)
    except OSError as error:
        emit("error", message=f"A model file couldn't be saved ({error.strerror}).", action="Check that the disk isn't full, then try again.")
        sys.exit(1)


if __name__ == "__main__":
    main()
