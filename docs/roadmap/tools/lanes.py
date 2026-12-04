#!/usr/bin/env python3
"""Coordinates the lane computers: one merge train at a time, run by the strongest computer.

The state is `state.json` on branch `lane-coord` of the fork. Every change is a plain fast-forward
push, so when two computers change it at once one push is refused and that computer reads again:
the branch is the lock. The fork is public: the state holds no computer names, paths or logs.

  lanes.py setup A|B|C      once per computer; from then on `git lanes <command>` in any worktree
  lanes.py update           takes the newest lanes.py of docs/architecture-first
  lanes.py watch            leave running in a terminal on every computer: sign of life, and the
                            trains when this is the strongest one
  lanes.py ready <branch>   queue a reviewed, pushed branch; its code is frozen from here on
  lanes.py unready <branch> take it out of the queue
  lanes.py wait <branch>    ends when the branch was merged or came back
  lanes.py status           who runs trains, the queue, what came back
  lanes.py cargo <args>     every cargo build and test of a lane: waits for a free build permit of
                            this computer and never mixes the code of two worktrees

Needs Python 3.9, git, gh and cargo-nextest. Tests: python test_lanes.py
"""
import ctypes
import json
import os
import random
import re
import shutil
import subprocess
import sys
import threading
import time
import uuid
from pathlib import Path

STATE, TARGET, REPO = "lane-coord", "arch/next", "Wildness7471/OpenECraft"
DOCS = "origin/docs/architecture-first"
VERSION = 1  # of the state; a computer with an older script stops
RUN = uuid.uuid4().hex[:12]  # this process, so that two of one lane are told apart
FRESH = 45 * 60  # a computer whose last sign of life is older does not count
BEAT = 15 * 60
POLL = 5 * 60
DISK_GB = 40
GATE_HOURS = 3
WASM = "-p openecraft -p openecraft-parts-manager -p openecraft-website --target wasm32-unknown-unknown"
# The known warnings of the progress README: message and file.
KNOWN = re.compile(r"loop variable `\w+` is (only )?used to index[^\n]*\n\s+--> \S*(epr.convert|harness_ui)\.rs")
MACHINE = re.compile(
    r"os error 1455|os error 112\b|paging file|memory allocation of|out of memory|No space left|not enough space"
    r"|0xc000012d|0xc000001d|0xc0000005|STATUS_|invalid metadata files|cannot be mapped|SIGKILL", re.I)
# The JSON store rule of the progress README (decision 0.18, first a pause): while its heading is
# there, nothing is queued or merged that builds on SQLite.
PAUSE = ("docs/roadmap/progress/README.md", ("\n## JSON store only", "\n## Storage pause"))
SQLITE = "crates/openecraft-store-sqlite/"
SQL = re.compile(r"\b(?:CREATE|ALTER|DROP)\s+(?:TABLE|INDEX|VIEW|TRIGGER)\b|\bINSERT\s+(?:OR\s+\w+\s+)?INTO\b"
                 r"|\bPRAGMA\s+user_version", re.I)
STORE = re.compile(r"\brusqlite\b|\bSqliteStore\b|\bopenecraft[_-]store[_-]sqlite\b")
WAIVER = re.compile(r"^Storage-pause:[ \t]*(\S.*)$", re.M)
FAILED = re.compile(r"^\s+(?:FAIL|TIMEOUT|SIG\w+|ABORT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)\s*$", re.M)


class Stop(Exception):
    """Ends a command with a message for the user."""


def git(*args, cwd=None, data=None, ok=False):
    # Bytes, not text: Windows would turn line ends into CRLF in the data.
    r = subprocess.run(["git", *args], cwd=cwd, input=data and data.encode(), capture_output=True)
    r.stdout, r.stderr = (b.decode("utf-8", "replace") for b in (r.stdout, r.stderr))
    if r.returncode and not ok:
        raise Stop(f"git {' '.join(args[:3])} failed: {r.stderr.strip()[-600:]}")
    return r if ok else r.stdout.strip()


def fetch():
    """Agents in other worktrees fetch into the same refs at the same time: try again."""
    for _ in range(5):
        r = git("fetch", "-q", "origin", ok=True)
        if r.returncode == 0:
            return
        time.sleep(random.uniform(0.5, 3))
    raise Stop(f"git fetch failed: {r.stderr.strip()[-400:]}")


def sha(ref):
    r = git("rev-parse", "-q", "--verify", ref + "^{commit}", ok=True)
    return r.stdout.strip() if r.returncode == 0 else None


def is_ancestor(a, b):
    return git("merge-base", "--is-ancestor", a, b, ok=True).returncode == 0


def lane():
    name = git("config", "openecraft.lane", ok=True).stdout.strip()
    if not name:
        raise Stop("This computer has no lane yet: run lanes.py setup A|B|C")
    return name


# --- shared state ------------------------------------------------------------------------------

def read_state():
    """The state and the commit it was read from."""
    tip = git("ls-remote", "origin", f"refs/heads/{STATE}").split("\t")[0]
    s = {}
    if tip:
        # Only the objects: other processes of this computer fetch into the same refs.
        git("fetch", "-q", "--refmap=", "--no-write-fetch-head", "origin", f"refs/heads/{STATE}")
        s = json.loads(git("show", f"{tip}:state.json"))
    if s.get("version", VERSION) > VERSION:
        raise Stop("A newer lanes.py wrote the state: fetch it from docs/architecture-first")
    s["version"] = VERSION
    for key in ("machines", "ready", "returned", "merged", "passed", "sick"):
        s.setdefault(key, {})
    s.setdefault("train", None)
    return s, tip


def update(change, message):
    """Applies `change(state)` and pushes it; a refused push reads the new state and tries
    again. `change` returns False to leave the state alone; then so does this."""
    for attempt in range(12):
        s, tip = read_state()
        if change(s) is False:
            return False
        for key in ("merged", "passed", "returned", "sick"):  # the newest 60
            s[key] = dict(sorted(s[key].items(), key=lambda kv: kv[1]["at"])[-60:])
        blob = git("hash-object", "-w", "--stdin", data=json.dumps(s, indent=1, sort_keys=True) + "\n")
        tree = git("mktree", data=f"100644 blob {blob}\tstate.json\n")
        commit = git("commit-tree", tree, *(["-p", tip] if tip else []), "-m", message)
        r = git("push", "-q", "origin", f"{commit}:refs/heads/{STATE}", ok=True)
        if r.returncode == 0:
            return True
        if not re.search(r"rejected|cannot lock ref|failed to update|non-fast-forward", r.stderr):
            raise Stop(f"The state could not be pushed: {r.stderr.strip()[-400:]}")
        time.sleep(random.uniform(0.2, 1 + attempt))
    raise Stop("The state could not be pushed: it changes all the time")


# --- which computer runs trains ----------------------------------------------------------------

def ram_gb():
    if os.name == "nt":
        class Mem(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
                (n, ctypes.c_ulonglong) for n in ("total", "free", "ptotal", "pfree", "vtotal", "vfree", "ext")]
        m = Mem(length=ctypes.sizeof(Mem))
        ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m))
        return m.total / 2**30
    return os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") / 2**30


def jobs():
    """Parallel compiler runs that fit in memory beside a lane's own work: one per 6 GB."""
    return max(1, min(os.cpu_count() or 1, int(ram_gb() // 6)))


def strength():
    """Memory decides first, then the processor."""
    return round(jobs() * 100 + (os.cpu_count() or 1))


def runner(s, now):
    """The strongest computer that is alive and fit; a tie goes to the first letter."""
    alive = [(-m["strength"], name) for name, m in s["machines"].items()
             if now - m["seen"] < FRESH and m.get("unfit_until", 0) < now]
    return min(alive)[1] if alive else None


def holder(s, now):
    t = s["train"]
    return t["lane"] if t and now - t["seen"] < FRESH else None


def mine(s, me):
    return bool(s["train"]) and s["train"]["lane"] == me and s["train"]["run"] == RUN


def beat(me, unfit=None):
    def change(s):
        now = time.time()
        m = s["machines"].setdefault(me, {})
        m.update(seen=now, strength=strength())
        if unfit:
            m["unfit_until"] = now + unfit
        if mine(s, me):
            s["train"]["seen"] = now
    update(change, f"{me}: alive")


# --- merging -----------------------------------------------------------------------------------

def merge_config():
    """Catalogs and the changelog keep the lines of both sides (tidy sorts the catalogs)."""
    f = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")) / "lanes-attributes"
    f.write_text("*.tsv merge=union\nCHANGELOG.md merge=union\n", encoding="utf-8")
    return ["-c", f"core.attributesFile={f.as_posix()}"]


def conflicts(base, tip):
    """The files that conflict when `tip` is merged into `base`; no working tree needed."""
    r = git(*merge_config(), "merge-tree", "--write-tree", "--name-only", "--no-messages", base, tip, ok=True)
    if r.returncode > 1:
        raise Stop(f"git merge-tree failed: {r.stderr.strip()[-400:]}")
    return r.stdout.split("\n")[1:] if r.returncode else []


def storage_pause(base, tip):
    """What `tip` adds that builds on SQLite while the JSON store rule holds: SQL statements, new
    files of the SQLite store and new uses of it outside the store and the parts server. A
    commit line `Storage-pause: <why>` lets it through (a fix that keeps the store compiling)."""
    readme = git("show", f"{DOCS}:{PAUSE[0]}", ok=True)
    if readme.returncode or not any(h in readme.stdout for h in PAUSE[1]):
        return []
    found, counts, path = [], {}, None
    for line in git("diff", "--name-only", "--diff-filter=A", f"{base}...{tip}").splitlines():
        if line.startswith(SQLITE) and not line.endswith("/tests.rs"):
            found.append(f"new file {line}")
    for line in git("diff", "-U0", "--no-renames", "--no-color", f"{base}...{tip}").splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
        elif path and line[:1] in "+-" and not line.startswith("--- "):
            sign = 1 if line[0] == "+" else -1
            c = counts.setdefault(path, [0, 0])
            c[0] += sign * len(SQL.findall(line))
            c[1] += sign * len(STORE.findall(line))
    for path, (sql, store) in sorted(counts.items()):
        if sql > 0 and not path.startswith("parts-server/"):
            found.append(f"SQL in {path}")
        if store > 0 and not path.startswith((SQLITE, "parts-server/")):
            found.append(f"a new use of the SQLite store in {path}")
    if found:
        waiver = WAIVER.search(git("log", "--format=%B", f"{base}..{tip}"))
        if waiver:
            print(f"Storage pause waived for {tip[:8]}: {waiver.group(1)}", flush=True)
            return []
    return found


def worktree():
    root = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")).parent
    path = root / ".claude" / "worktrees" / "lanes-train"
    if not path.exists():
        git("worktree", "add", "-q", "--detach", str(path), f"origin/{TARGET}")
    return path


def checkout(wt, ref):
    """Only ever used in the train's own worktree: what is left there is from a train."""
    git("merge", "--abort", cwd=wt, ok=True)
    git("checkout", "-q", "--force", "--detach", ref, cwd=wt)


def build(wt, queue, tidy):
    """Merges the queue onto arch/next. Returns the steps [(branch, commit)], where the first
    is the base, and the branches that conflict with their files."""
    checkout(wt, f"origin/{TARGET}")
    steps, bad = [(None, git("rev-parse", "HEAD", cwd=wt))], {}
    for branch, entry in queue:
        # A branch built on another one brings its code along, so it waits for it.
        merged = [b for b, _ in steps]
        missing = [b for b, c in entry.get("on", {}).items() if b not in merged and not is_ancestor(c, steps[0][1])]
        if missing:
            bad[branch] = ["builds on " + ", ".join(missing) + ", which is not merged"]
            continue
        paused = storage_pause(steps[0][1], entry["sha"])
        if paused:
            bad[branch] = ["storage pause (decision 0.18): " + "; ".join(paused)]
            continue
        r = git(*merge_config(), "merge", "-q", "--no-ff", "-m", f"Merge {branch} into {TARGET}", entry["sha"],
                cwd=wt, ok=True)
        if r.returncode:
            files = git("diff", "--name-only", "--diff-filter=U", cwd=wt).split()
            if not files:
                raise Stop(f"{branch} could not be merged: {(r.stdout + r.stderr).strip()[-400:]}")
            bad[branch] = files
            git("merge", "--abort", cwd=wt)
            continue
        tidy(wt)
        if git("status", "--porcelain", "-uno", cwd=wt):
            git("commit", "-qam", f"Tidy the catalog after {branch}", cwd=wt)
        steps.append((branch, git("rev-parse", "HEAD", cwd=wt)))
    return steps, bad


# --- gates -------------------------------------------------------------------------------------

class Gates:
    """The full gates. `run` gives None when they pass, else (kind, detail): `machine` (memory,
    disk: nobody's fault) or `code` with the command that shows the failure again."""

    def __init__(self):
        home = git("config", "openecraft.trainTarget", ok=True).stdout.strip()
        self.target = Path(home or Path.home() / "openecraft-slots" / "train")
        self.target.mkdir(parents=True, exist_ok=True)
        self.jobs = jobs()
        self.log = self.target / "lanes-gates.log"

    def cargo(self, wt, line):
        env = dict(os.environ, CARGO_TARGET_DIR=str(self.target), CARGO_TERM_COLOR="never")
        with permit("the train"), open(self.log, "w", encoding="utf-8") as f:
            p = subprocess.Popen(["cargo", *line], cwd=wt, env=env, stdout=f, stderr=subprocess.STDOUT)
            try:
                code = p.wait(GATE_HOURS * 3600)
            except subprocess.TimeoutExpired:
                if os.name == "nt":
                    subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True)
                p.kill()
                raise Unfit(f"a gate took longer than {GATE_HOURS} hours")
        return code, self.log.read_text(encoding="utf-8", errors="replace")

    def tidy(self, wt):
        code, out = self.cargo(wt, ["run", "-q", "-j", str(self.jobs), "-p", "openecraft-i18n", "--example", "tidy"])
        if code and MACHINE.search(out):
            raise Unfit("out of memory or disk while running tidy")

    def check(self, wt, line):
        """One gate: None, or (kind, detail, line that repeats only the failure)."""
        code, out = self.cargo(wt, line)
        if line[0] == "clippy":
            found = re.findall(r"^(?:warning|error)(?:\[\w+\])?: [^\n]*\n\s+--> \S+", out, re.M)
            new = [w.split("\n")[0] + " " + w.split("--> ")[1] for w in found if not KNOWN.search(w)]
            if not code and not new:
                return None
            kind, what, again = "code", "; ".join(new[:5]) or "clippy failed", line
        else:
            if not code:
                return None
            tests = sorted(set(FAILED.findall(out)))
            kind, what, again = "code", ", ".join(t for _, t in tests[:8]) or "the tests do not compile", line
            if tests:
                # Without the binary: nextest refuses a filter whose binary an older commit lacks.
                only = " | ".join(sorted({f"test(={t})" for _, t in tests}))
                return kind, what, [*line, "--no-tests=pass", "-E", only]
        # An error at a place in the code is the code's. Without one, a crash of the compiler for
        # lack of memory can look the same: `run` tries again with one job.
        if code and not re.search(r"^error(\[\w+\])?: [^\n]*\n\s+--> ", out, re.M):
            kind = "machine" if MACHINE.search(out) else "unclear"
            what = "the compiler ran out of memory or disk" if kind == "machine" else "the build fails without a place"
        return kind, what, again

    def run(self, wt, sick=False):
        """`sick`: another computer gave up on the same code, so a failure is the code's."""
        if shutil.disk_usage(self.target).free < DISK_GB * 2**30:
            raise Unfit(f"less than {DISK_GB} GB free")
        # A test that hangs ends after 20 minutes; the config of the repository only warns.
        hang = self.target / "lanes-nextest.toml"
        hang.write_text('[profile.default]\nslow-timeout = { period = "60s", terminate-after = 20 }\n', encoding="utf-8")
        for make in (
            lambda: ["clippy", "-j", str(self.jobs), "--workspace", "--all-targets"],
            lambda: ["clippy", "-j", str(self.jobs), *WASM.split()],
            lambda: ["nextest", "run", "--config-file", str(hang), "--build-jobs", str(self.jobs), "-j",
                     str(max(2, self.jobs * 2)), "--workspace", "--no-fail-fast"],
        ):
            bad = self.check(wt, make())
            if bad and bad[0] != "code":
                self.jobs = 1
                bad = self.check(wt, make())
            if bad and bad[0] == "machine" and not sick:
                raise Unfit(bad[1])
            if bad and "-E" in bad[2] and not self.check(wt, bad[2]):
                print(f"Flaky, passed when run again alone: {bad[1]}", flush=True)
                bad = None
            if bad:
                return bad
        return None


class Unfit(Exception):
    """This computer cannot run the gates now; the next strongest takes over."""


def culprit(wt, steps, bad, gates):
    """The first branch of the train with the failure, found by bisection with only the failing
    check. None when arch/next itself fails."""
    def fails(i):
        checkout(wt, steps[i][1])
        r = gates.check(wt, bad[2])
        if r and r[0] == "machine" and bad[0] != "machine":
            raise Unfit(r[1])
        return bool(r)

    if fails(0):
        return None
    low, high = 0, len(steps) - 1  # low passes, high fails
    while high - low > 1:
        mid = (low + high) // 2
        low, high = (low, mid) if fails(mid) else (mid, high)
    return steps[high][0]


# --- the train ---------------------------------------------------------------------------------

def send_back(branch, why, files=()):
    def change(s):
        e = s["ready"].pop(branch, None)
        if e is None:
            return False
        s["returned"][branch] = {"lane": e["lane"], "sha": e["sha"], "why": why, "files": list(files)[:20],
                                 "at": time.time()}
    update(change, f"{branch} goes back: {why}"[:120])
    print(f"{branch} goes back to its lane: {why}", flush=True)


def take_lock(me):
    def change(s):
        now = time.time()
        if runner(s, now) != me or (holder(s, now) and not mine(s, me)) or not s["ready"]:
            return False
        if s.get("broken") and s["broken"] == sha(f"origin/{TARGET}"):
            return False
        s["train"] = {"lane": me, "run": RUN, "seen": now}
    return update(change, f"{me}: train starts")


def hold(path):
    """Locks a file for this process (the system lets go when it ends), or gives None."""
    path.parent.mkdir(parents=True, exist_ok=True)
    f = open(path, "a+")
    try:
        if os.name == "nt":
            import msvcrt
            f.seek(0)
            msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return f
    except OSError:
        f.close()
        return None


def slots():
    return Path.home() / "openecraft-slots"


class permit:
    """One of the builds this computer can run at once: one per 16 GB of memory. The gates of a
    train take one too. `prefer` is the slot this worktree built in last."""

    def __init__(self, who, prefer=None):
        self.who, self.prefer = who, prefer

    def __enter__(self):
        numbers = list(range(1, max(1, round(ram_gb() / 16)) + 1))
        numbers.sort(key=lambda n: n != self.prefer)
        said = False
        while True:
            for n in numbers:
                self.file = hold(slots() / f"{n}.lock")
                if self.file:
                    return n
            if not said:
                print(f"All builds of this computer are taken; {self.who} waits", file=sys.stderr, flush=True)
                said = True
            time.sleep(5)

    def __exit__(self, *_):
        self.file.close()


def freshen(root):
    """Cargo names a workspace crate alike in every worktree and compares only times: marking the
    sources as new makes it build this worktree's code; the dependencies stay built."""
    for f in git("ls-files", "-coz", "--exclude-standard", cwd=root).split("\0"):
        if f and (root / f).is_file():
            os.utime(root / f)


def drop_lock(me):
    def change(s):
        if not mine(s, me):
            return False
        s["train"] = None
    update(change, f"{me}: train ends")


def current_queue():
    """The queue in its order. A branch that moved after it was queued was not reviewed as it
    is now and goes back; one that is merged already is done."""
    fetch()
    s, _ = read_state()
    queue = []
    for branch, e in sorted(s["ready"].items(), key=lambda kv: kv[1]["at"]):
        if is_ancestor(e["sha"], f"origin/{TARGET}"):
            done([(branch, e["sha"])])
        elif sha(f"origin/{branch}") != e["sha"]:
            send_back(branch, "the branch moved after it was queued")
        else:
            queue.append((branch, e))
    return queue, s


def done(branches, tree=None):
    def change(s):
        for branch, commit in branches:
            e = s["ready"].pop(branch, None)
            if e:
                s["merged"][branch] = {"lane": e["lane"], "sha": commit, "at": time.time()}
        if tree:
            s["passed"][tree] = {"at": time.time()}
    update(change, "Merged: " + ", ".join(b for b, _ in branches) if branches else "Gates passed")


def train(me, gates):
    """One train: every queued branch of every lane, one run of the full gates, one push."""
    wt = worktree()
    while True:
        queue, s = current_queue()
        if not queue:
            return
        steps, bad = build(wt, queue, gates.tidy)
        for branch, files in bad.items():
            if files[0].startswith(("builds on ", "storage pause")):
                send_back(branch, files[0])
            else:
                send_back(branch, "conflicts with arch/next or a branch queued before it", files)
        if len(steps) == 1:
            return
        base, head = steps[0][1], steps[-1][1]
        tree = git("rev-parse", f"{head}^{{tree}}")
        print(f"Train on {base[:8]}: " + ", ".join(b for b, _ in steps[1:]), flush=True)
        try:
            failure = None if tree in s["passed"] else gates.run(wt, s["sick"].get(tree, {}).get("lane", me) != me)
        except Unfit:
            def sick(s):
                s["sick"][tree] = {"lane": me, "at": time.time()}
            update(sick, f"{me}: the gates could not run")
            raise
        if failure:
            print(f"Gates failed: {failure[1]}", flush=True)
            branch = culprit(wt, steps, failure, gates)
            if branch is None and failure[0] != "code":
                raise Unfit(failure[1])  # without a place in the code it may be this computer
            if branch is None:
                def change(s):
                    s["broken"] = base
                update(change, f"{TARGET} itself fails the gates")
                raise Stop(f"{TARGET} {base[:8]} itself fails: {failure[1]}. Fix it first; trains wait until it moves.")
            send_back(branch, f"gates: {failure[1]}"[:300])
            continue
        now, _ = read_state()
        if not mine(now, me) or holder(now, time.time()) != me:
            raise Stop("Another computer took the train over; nothing was pushed here")
        fetch()
        wanted = {b: e["sha"] for b, e in queue if b not in bad}
        changed = [b for b, c in wanted.items() if now["ready"].get(b, {}).get("sha") != c or sha(f"origin/{b}") != c]
        if changed:
            print(f"Changed during the train, building it again: {', '.join(changed)}", flush=True)
            continue
        r = git("push", "-q", "origin", f"{head}:refs/heads/{TARGET}", ok=True)
        if r.returncode:
            if not re.search(r"rejected|cannot lock ref|non-fast-forward", r.stderr):
                raise Stop(f"The push failed: {r.stderr.strip()[-400:]}")
            # Somebody pushed outside a train. The tested tree stays recorded.
            done([], tree)
            print(f"{TARGET} moved outside a train; building the train again", flush=True)
            continue
        done([(b, e["sha"]) for b, e in queue if b not in bad], tree)
        print(f"Merged into {TARGET} as {head[:8]}", flush=True)


def run_once(me, make_gates=Gates):
    """Runs a train if this computer is elected and something is queued."""
    fetch()
    if not take_lock(me):
        return False
    stop = threading.Event()

    def alive():
        while not stop.wait(BEAT):
            try:
                beat(me)
            except Exception as e:  # the next beat tries again; the push checks the lock
                print(f"No heartbeat: {e}", flush=True)
    threading.Thread(target=alive, daemon=True).start()
    try:
        train(me, make_gates())
    except Unfit as e:
        print(f"This computer pauses its trains for an hour: {e}", flush=True)
        beat(me, unfit=3600)
    finally:
        stop.set()
        drop_lock(me)
    return True


# --- commands ----------------------------------------------------------------------------------

def installed():
    return Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")) / "lanes.py"


def cmd_update():
    fetch()
    installed().write_text(git("show", f"{DOCS}:docs/roadmap/tools/lanes.py") + "\n", encoding="utf-8", newline="\n")
    print("Updated; start `git lanes watch` again")


def cmd_setup(name):
    if name not in ("A", "B", "C"):
        raise Stop("The lane is A, B or C")
    git("config", "openecraft.lane", name)
    installed().write_bytes(Path(__file__).read_bytes())
    git("config", "alias.lanes", f'!"{Path(sys.executable).as_posix()}" "{installed().as_posix()}"')
    beat(name)
    cmd_status()


def open_pulls():
    """The open pull requests into arch/next: branch and whether it is a draft."""
    r = subprocess.run(["gh", "pr", "list", "--repo", REPO, "--base", TARGET, "--state", "open", "--limit", "200",
                        "--json", "headRefName,isDraft"], capture_output=True, encoding="utf-8")
    if r.returncode:
        raise Stop(f"gh pr list failed: {r.stderr.strip()[-300:]}")
    return {p["headRefName"]: p["isDraft"] for p in json.loads(r.stdout)}


def built_on(branch, tip, s):
    """The queued branches this one contains, with their commits. Refuses a draft and a branch
    that would bring in a pull request nobody queued."""
    pulls = open_pulls()
    if pulls.get(branch, True):
        raise Stop(f"{branch} has no open pull request into {TARGET}, or it is a draft")
    on = {}
    for other in pulls:
        theirs = sha(f"origin/{other}")
        if other == branch or not theirs:
            continue
        base = git("merge-base", tip, theirs, ok=True).stdout.strip()
        if not base or base == tip or is_ancestor(base, f"origin/{TARGET}"):
            continue  # nothing unmerged in common, or the other one is built on this one
        if other not in s["ready"]:
            raise Stop(f"{branch} contains commits of {other}, which is not queued: queue that one first")
        if base != theirs:
            raise Stop(f"{branch} contains an older state of {other}: merge origin/{other} into it first")
        on[other] = theirs
    return on


def cmd_ready(branch):
    me = lane()
    fetch()
    tip = sha(f"origin/{branch}")
    if not tip:
        raise Stop(f"origin/{branch} does not exist: push it first")
    on = built_on(branch, tip, read_state()[0])
    files = conflicts(f"origin/{TARGET}", tip)
    if files:
        raise Stop(f"{branch} conflicts with {TARGET}; merge it first: " + ", ".join(f for f in files if f))
    paused = storage_pause(f"origin/{TARGET}", tip)
    if paused:
        raise Stop(f"{branch} builds on SQLite, which decision 0.18 rules out (progress README, JSON store only): "
                   + "; ".join(paused) + ". A fix that only keeps the store compiling names its reason in a "
                   "commit line 'Storage-pause: <why>'")

    def change(s):
        s["returned"].pop(branch, None)
        s["ready"][branch] = {"sha": tip, "lane": me, "on": on, "at": time.time()}
    update(change, f"{me}: {branch} is ready")
    print(f"Queued {branch} at {tip[:8]}; lane {runner(read_state()[0], time.time()) or '-'} runs the train")


def cmd_unready(branch):
    def change(s):
        return None if s["ready"].pop(branch, None) else False
    print("Taken out" if update(change, f"{branch} is not ready") else "Was not queued")


def cmd_status():
    s, _ = read_state()
    now = time.time()
    ago = lambda t: f"{(now - t) / 60:.0f} min ago"
    print(f"Runs trains: lane {runner(s, now) or 'none (no computer is watching)'}")
    for name, m in sorted(s["machines"].items()):
        print(f"  {name}: strength {m['strength']}, seen {ago(m['seen'])}"
              + (", paused" if m.get("unfit_until", 0) > now else ""))
    print(f"Train under way: {'lane ' + holder(s, now) if holder(s, now) else 'no'}")
    if s.get("broken"):
        print(f"{TARGET} {s['broken'][:8]} itself failed the gates")
    for branch, e in sorted(s["ready"].items(), key=lambda kv: kv[1]["at"]):
        print(f"Queued   [{e['lane']}] {branch} {e['sha'][:8]}")
    for branch, e in s["returned"].items():
        print(f"Returned [{e['lane']}] {branch}: {e['why']} {' '.join(e['files'])}")
    for branch, e in sorted(s["merged"].items(), key=lambda kv: -kv[1]["at"])[:5]:
        print(f"Merged   [{e['lane']}] {branch} {ago(e['at'])}")


def cmd_watch():
    me, started = lane(), False
    guard = hold(slots() / "watch.lock")
    if not guard:
        raise Stop("lanes.py watch already runs on this computer")

    def let_go(s):  # a lock of this lane is from a watch that ended, or the guard would be held
        if not s["train"] or s["train"]["lane"] != me:
            return False
        s["train"] = None
    last = 0
    while True:
        try:
            if not started:
                update(let_go, f"{me}: an ended train lets go")
                started = True
            if time.time() - last > BEAT:
                beat(me)
                last = time.time()
                print(time.strftime("%H:%M ") + f"trains run on lane {runner(read_state()[0], time.time())}", flush=True)
            run_once(me)
        except Exception as e:  # the network can be away, arch/next can be broken: go on
            print(f"{time.strftime('%H:%M')} {type(e).__name__}: {e}", flush=True)
        time.sleep(POLL)


def cmd_wait(branch):
    while True:
        s, _ = read_state()
        if branch not in s["ready"]:
            back, merged = s["returned"].get(branch), branch in s["merged"]
            print(f"{branch}: " + (" ".join([back["why"], *back["files"]]) if back else "merged" if merged else "not queued"))
            return
        time.sleep(60)


def cmd_cargo(*line):
    root = Path(git("rev-parse", "--show-toplevel"))
    owners = {n: slots() / f"{n}.owner" for n in range(1, 33)}

    def owner(n):
        return owners[n].read_text(encoding="utf-8") if owners[n].exists() else None
    last = next((n for n in owners if owner(n) == str(root)), None)
    with permit("this build", last) as n:
        if owner(n) != str(root):
            freshen(root)
            owners[n].write_text(str(root), encoding="utf-8")
        env = dict(os.environ, CARGO_TARGET_DIR=str(slots() / str(n)))
        return subprocess.run(["cargo", *line], env=env).returncode


def main(argv):
    for name in ("GIT_DIR", "GIT_WORK_TREE", "GIT_PREFIX", "GIT_INDEX_FILE"):  # of the alias
        os.environ.pop(name, None)
    commands = {"setup": cmd_setup, "update": cmd_update, "ready": cmd_ready, "unready": cmd_unready, "status": cmd_status,
                "watch": cmd_watch, "wait": cmd_wait, "cargo": cmd_cargo}
    try:
        if not argv or argv[0] not in commands:
            print(__doc__)
            return 2
        return commands[argv[0]](*argv[1:]) or 0
    except Stop as e:
        print(e)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
