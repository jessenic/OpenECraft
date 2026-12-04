"""Tests of lanes.py on throwaway repositories: a bare origin and one clone per computer."""
import os
import subprocess
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

import lanes

KW = dict(check=True, capture_output=True, encoding="utf-8")


class FakeGates:
    """The gates fail while a file of the checkout says `bad`; `log` is read by `culprit`."""
    runs = 0
    kind = "code"

    def __init__(self):
        self.log = Path(tempfile.mkdtemp()) / "log"
        self.log.write_text("")

    def tidy(self, wt):
        pass

    def check(self, wt, line):
        bad = [f.name for f in Path(wt).glob("*.rs") if "bad" in f.read_text()]
        return ("code", f"test of {bad[0]}", line) if bad else None

    def run(self, wt, sick=False):
        type(self).runs += 1
        if self.kind == "machine":
            raise lanes.Unfit("no memory")
        return self.check(wt, ["x"])


class Lanes(unittest.TestCase):
    def setUp(self):
        self.old = os.getcwd()
        self.tmp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.root = Path(self.tmp.name)
        subprocess.run(["git", "init", "-q", "--bare", "-b", "arch/next", "origin"], cwd=self.root, **KW)
        for name in "AB":
            subprocess.run(["git", "clone", "-q", "origin", name], cwd=self.root, **KW)
            for k, v in (("user.name", "t"), ("user.email", "t@example.com"), ("core.autocrlf", "false"),
                         ("core.hooksPath", str(self.root / "no-hooks")), ("openecraft.lane", name)):
                subprocess.run(["git", "config", k, v], cwd=self.root / name, **KW)
        self.on("A")
        self.commit("arch/next", {"base.rs": "ok\n", "de.tsv": "a\nm\nz\n"})
        FakeGates.runs, FakeGates.kind = 0, "code"
        self.strength = {"A": 100, "B": 300}
        self.patch = mock.patch.object(lanes, "strength", lambda: self.strength[lanes.lane()])
        self.patch.start()
        self.drafts = set()
        self.gh = mock.patch.object(lanes, "open_pulls", self.pulls)
        self.gh.start()
        self.home = mock.patch.object(lanes, "slots", lambda: self.root / "slots")
        self.home.start()

    def tearDown(self):
        self.patch.stop()
        self.gh.stop()
        self.home.stop()
        os.chdir(self.old)
        self.tmp.cleanup()

    def pulls(self):
        refs = lanes.git("for-each-ref", "--format=%(refname:lstrip=3)", "refs/remotes/origin/feat").split()
        return {b: b in self.drafts for b in refs if not lanes.is_ancestor(f"origin/{b}", "origin/arch/next")}

    def on(self, name):
        os.chdir(self.root / name)

    def commit(self, branch, files, base="origin/arch/next"):
        """Commits files to a new branch (or arch/next) and pushes it."""
        lanes.fetch()
        if lanes.sha(base):
            lanes.git("checkout", "-q", "--detach", base)
        for f, text in files.items():
            Path(f).parent.mkdir(parents=True, exist_ok=True)
            Path(f).write_text(text, newline="\n")
        lanes.git("add", "-A")
        lanes.git("commit", "-qm", branch)
        lanes.git("push", "-q", "origin", f"HEAD:refs/heads/{branch}")
        lanes.fetch()

    def state(self):
        return lanes.read_state()[0]

    def landed(self, f):
        lanes.fetch()
        return lanes.git("cat-file", "-e", f"origin/arch/next:{f}", ok=True).returncode == 0

    def both_alive(self):
        for name in "AB":
            self.on(name)
            lanes.beat(name)

    def test_the_strongest_computer_merges_the_branches_of_all_lanes_in_one_run(self):
        self.both_alive()
        self.on("A")
        self.commit("feat/a", {"a.rs": "ok"})
        lanes.cmd_ready("feat/a")
        self.assertFalse(lanes.run_once("A", FakeGates))
        self.on("B")
        self.commit("feat/b", {"b.rs": "ok"})
        lanes.cmd_ready("feat/b")
        self.assertTrue(lanes.run_once("B", FakeGates))
        self.assertTrue(self.landed("a.rs") and self.landed("b.rs"))
        s = self.state()
        self.assertEqual((FakeGates.runs, s["ready"], s["train"]), (1, {}, None))
        self.assertEqual({b: e["lane"] for b, e in s["merged"].items()}, {"feat/a": "A", "feat/b": "B"})

    def test_the_next_computer_takes_over_when_the_strongest_is_away_or_unfit(self):
        self.both_alive()
        now = time.time()
        s = self.state()
        self.assertEqual(lanes.runner(s, now), "B")
        s["machines"]["B"]["seen"] = now - lanes.FRESH - 1
        self.assertEqual(lanes.runner(s, now), "A")
        self.on("B")
        self.commit("feat/b", {"b.rs": "ok"})
        lanes.cmd_ready("feat/b")
        FakeGates.kind = "machine"
        lanes.run_once("B", FakeGates)
        s = self.state()
        self.assertEqual((lanes.runner(s, time.time()), s["train"], list(s["ready"])), ("A", None, ["feat/b"]))
        FakeGates.kind = "code"
        self.on("A")
        self.assertTrue(lanes.run_once("A", FakeGates))
        self.assertTrue(self.landed("b.rs"))

    def test_only_the_branch_that_breaks_the_gates_goes_back(self):
        self.both_alive()
        for n, text in (("1", "ok"), ("2", "ok"), ("3", "bad"), ("4", "ok")):
            self.commit(f"feat/{n}", {f"f{n}.rs": text})
            lanes.cmd_ready(f"feat/{n}")
        lanes.run_once("B", FakeGates)
        self.assertEqual([self.landed(f"f{n}.rs") for n in "1234"], [True, True, False, True])
        s = self.state()
        self.assertEqual(list(s["returned"]), ["feat/3"])
        self.assertIn("f3.rs", s["returned"]["feat/3"]["why"])
        self.assertEqual(FakeGates.runs, 2)

    def test_conflicts_go_back_and_both_sides_of_a_catalog_stay(self):
        self.both_alive()
        self.commit("feat/1", {"base.rs": "one\n", "de.tsv": "a\nm\nn1\nz\n"})
        self.commit("feat/2", {"base.rs": "two\n"})
        self.commit("feat/3", {"de.tsv": "a\nm\nn2\nz\n"})
        for n in "123":
            lanes.cmd_ready(f"feat/{n}")
        lanes.run_once("B", FakeGates)
        s = self.state()
        self.assertEqual(s["returned"]["feat/2"]["files"], ["base.rs"])
        lanes.fetch()
        self.assertEqual(lanes.git("show", "origin/arch/next:de.tsv").split(), ["a", "m", "n1", "n2", "z"])
        with self.assertRaisesRegex(lanes.Stop, "base.rs"):
            lanes.cmd_ready("feat/2")

    def test_a_branch_that_moved_after_its_review_is_not_merged(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "ok"})
        lanes.cmd_ready("feat/1")
        self.commit("feat/1", {"later.rs": "ok"}, base="origin/feat/1")
        lanes.run_once("B", FakeGates)
        self.assertFalse(self.landed("a.rs"))
        self.assertIn("moved", self.state()["returned"]["feat/1"]["why"])

    def test_a_push_outside_a_train_is_never_overwritten(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "ok"})
        lanes.cmd_ready("feat/1")
        test = self

        class Interrupted(FakeGates):
            def run(self, wt, sick=False):
                if type(self).runs == 0:
                    test.commit("arch/next", {"outside.rs": "ok"})
                return super().run(wt)
        Interrupted.runs = 0
        lanes.run_once("B", Interrupted)
        self.assertTrue(self.landed("outside.rs") and self.landed("a.rs"))
        self.assertEqual(Interrupted.runs, 2)

    def test_a_broken_base_blames_no_branch_and_waits(self):
        self.both_alive()
        self.commit("arch/next", {"old.rs": "bad"})
        self.commit("feat/1", {"a.rs": "ok"})
        lanes.cmd_ready("feat/1")
        with self.assertRaisesRegex(lanes.Stop, "itself fails"):
            lanes.run_once("B", FakeGates)
        self.assertEqual((list(self.state()["ready"]), self.state()["train"]), (["feat/1"], None))
        self.assertFalse(lanes.run_once("B", FakeGates))
        self.commit("arch/next", {"old.rs": "ok"})
        self.assertTrue(lanes.run_once("B", FakeGates))
        self.assertTrue(self.landed("a.rs"))

    def test_a_computer_that_cannot_build_does_not_call_the_base_broken(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "ok"})
        lanes.cmd_ready("feat/1")

        class Weak(FakeGates):
            def check(self, wt, line):
                return "unclear", "the build fails without a place", line
        lanes.run_once("B", Weak)
        s = self.state()
        self.assertEqual((s.get("broken"), list(s["ready"]), lanes.runner(s, time.time())), (None, ["feat/1"], "A"))

    def test_setup_gives_the_git_command(self):
        self.on("A")
        lanes.cmd_setup("A")
        lanes.git("worktree", "add", "-q", "--detach", "../other")
        os.chdir("../other")
        self.assertIn("Runs trains: lane A", lanes.git("lanes", "status"))

    def test_writes_at_the_same_time_lose_nothing(self):
        self.on("A")

        def add(i):
            def change(s):
                s["merged"][str(i)] = {"lane": "A", "sha": "", "at": i}
            lanes.update(change, "t")
        threads = [threading.Thread(target=add, args=(i,)) for i in range(5)]
        [t.start() for t in threads]
        [t.join() for t in threads]
        self.assertEqual(len(self.state()["merged"]), 5)

    def test_a_lock_is_not_taken_while_its_holder_is_alive(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "ok"})
        lanes.cmd_ready("feat/1")

        def held(seen):
            def change(s):
                s["train"] = {"lane": "B", "run": "another process", "seen": seen}
            lanes.update(change, "t")
        held(time.time())
        self.assertFalse(lanes.run_once("B", FakeGates))
        held(time.time() - lanes.FRESH - 1)
        self.assertTrue(lanes.run_once("B", FakeGates))

    def gate(self, code, out, line):
        g = lanes.Gates.__new__(lanes.Gates)
        g.cargo = lambda wt, line: (code, out)
        return g.check(".", line)

    def test_gate_output_is_read(self):
        fail = "        FAIL [   0.016s] (3477/4364) openecraft-i18n translate::tests::sorted\n" \
               "        FAIL [   0.265s] ( 146/4364) openecraft::bin/openecraft conventions::tests::drag\n"
        kind, what, again = self.gate(100, fail, ["nextest", "run"])
        self.assertEqual((kind, what), ("code", "translate::tests::sorted, conventions::tests::drag"))
        self.assertIn("test(=conventions::tests::drag)", again[-1])
        crash = "error: could not compile `openecraft-core` (lib)\n"
        self.assertEqual(self.gate(101, crash, ["nextest", "run"])[0], "unclear")
        lld = "error: linking with `rust-lld.exe` failed: exit code: 0xc000001d\n  |\n" + crash
        self.assertEqual(self.gate(101, lld, ["nextest", "run"])[0], "machine")
        real = "error[E0432]: unresolved import `a::b`\n --> crates\\x\\src\\host.rs:7:21\n" + crash
        self.assertEqual(self.gate(101, real, ["nextest", "run"])[0], "code")
        known = "warning: the loop variable `pi` is used to index `file.plants`\n" \
                "    --> crates\\openecraft-core\\src\\epr\\convert.rs:1286:19\n" \
                "note: for this index operation\n    --> crates\\openecraft-core\\src\\epr\\convert.rs:1288:26\n" \
                "warning: `openecraft-core` (lib) generated 1 warning\n"
        self.assertIsNone(self.gate(0, known, ["clippy"]))
        new = known + "warning: unused variable: `x`\n  --> a.rs:1:2\n"
        self.assertEqual(self.gate(0, new, ["clippy"])[:2], ("code", "warning: unused variable: `x` a.rs:1:2"))

    def test_a_draft_and_a_branch_on_an_unqueued_one_are_refused(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "ok"})
        self.commit("feat/2", {"b.rs": "ok"}, base="origin/feat/1")
        self.drafts = {"feat/1"}
        with self.assertRaisesRegex(lanes.Stop, "draft"):
            lanes.cmd_ready("feat/1")
        with self.assertRaisesRegex(lanes.Stop, "queue that one first"):
            lanes.cmd_ready("feat/2")
        self.drafts = set()
        lanes.cmd_ready("feat/1")
        lanes.cmd_ready("feat/2")
        lanes.run_once("B", FakeGates)
        self.assertTrue(self.landed("a.rs") and self.landed("b.rs"))

    def test_the_storage_pause_keeps_sqlite_work_out(self):
        self.both_alive()
        pause = "# Progress\n\n## JSON store only (decision 0.18)\n\nNo SQLite work.\n"
        self.commit("docs/architecture-first", {"docs/roadmap/progress/README.md": pause})
        self.commit("feat/sql", {"crates/openecraft-store-sqlite/src/ops.rs": "fn ops() {}\n"})
        self.commit("feat/caller", {"cli.rs": "use openecraft_store_sqlite::SqliteStore;\n"})
        self.commit("feat/schema", {"store.rs": 'const S: &str = "CREATE TABLE ops (id INTEGER)";\n'})
        self.commit("feat/plain", {"plain.rs": "ok"})
        for branch, why in (("feat/sql", "new file"), ("feat/caller", "new use"), ("feat/schema", "SQL in store.rs")):
            with self.assertRaisesRegex(lanes.Stop, why):
                lanes.cmd_ready(branch)
        lanes.cmd_ready("feat/plain")
        lanes.git("checkout", "-q", "--detach", "origin/feat/caller")
        lanes.git("commit", "-q", "--allow-empty", "-m", "Fix the build\n\nStorage-pause: keeps the store compiling")
        lanes.git("push", "-q", "origin", "HEAD:refs/heads/feat/caller")
        lanes.fetch()
        lanes.cmd_ready("feat/caller")
        lanes.run_once("B", FakeGates)
        self.assertTrue(self.landed("plain.rs") and self.landed("cli.rs"))
        # A branch queued before the pause goes back at the train.
        self.commit("docs/architecture-first", {"docs/roadmap/progress/README.md": "# Progress\n"},
                    base="origin/docs/architecture-first")
        lanes.cmd_ready("feat/schema")
        self.commit("docs/architecture-first", {"docs/roadmap/progress/README.md": pause},
                    base="origin/docs/architecture-first")
        lanes.run_once("B", FakeGates)
        self.assertFalse(self.landed("store.rs"))
        self.assertIn("storage pause", self.state()["returned"]["feat/schema"]["why"])

    def test_a_branch_goes_back_with_the_one_it_is_built_on(self):
        self.both_alive()
        self.commit("feat/1", {"a.rs": "bad"})
        self.commit("feat/2", {"b.rs": "ok"}, base="origin/feat/1")
        self.commit("feat/3", {"c.rs": "ok"})
        for n in "123":
            lanes.cmd_ready(f"feat/{n}")
        lanes.run_once("B", FakeGates)
        self.assertEqual([self.landed(f) for f in ("a.rs", "b.rs", "c.rs")], [False, False, True])
        self.assertEqual(sorted(self.state()["returned"]), ["feat/1", "feat/2"])

    def test_a_branch_taken_out_during_the_gates_does_not_land(self):
        self.both_alive()
        for n in "12":
            self.commit(f"feat/{n}", {f"f{n}.rs": "ok"})
            lanes.cmd_ready(f"feat/{n}")

        class Changed(FakeGates):
            def run(self, wt, sick=False):
                if type(self).runs == 0:
                    lanes.cmd_unready("feat/1")
                return super().run(wt)
        Changed.runs = 0
        lanes.run_once("B", Changed)
        self.assertEqual([self.landed("f1.rs"), self.landed("f2.rs")], [False, True])

    def test_code_another_computer_gave_up_on_is_judged(self):
        g = lanes.Gates.__new__(lanes.Gates)
        g.target, g.jobs = self.root, 2
        g.check = lambda wt, line: ("machine", "crash", line)
        with mock.patch.object(lanes, "DISK_GB", 0):
            with self.assertRaises(lanes.Unfit):
                g.run(".")
            self.assertEqual(g.run(".", sick=True)[1], "crash")

    def test_a_newer_state_stops_an_older_script(self):
        self.on("B")
        with mock.patch.object(lanes, "VERSION", 2):
            lanes.beat("B")
        with self.assertRaisesRegex(lanes.Stop, "newer"):
            lanes.read_state()

    def test_worktrees_in_turn_build_their_own_code(self):
        """The bug of a shared target folder: cargo ran the code of the other worktree."""
        for name in "AB":
            self.on(name)
            Path("src").mkdir()
            Path("Cargo.toml").write_text('[package]\nname = "who"\nversion = "0.1.0"\nedition = "2021"\n')
            Path("src/main.rs").write_text(f'fn main() {{ println!("{name}") }}')
        out = ""
        with mock.patch.object(lanes, "ram_gb", lambda: 16):
            for name in "ABAB":
                self.on(name)
                self.assertEqual(lanes.cmd_cargo("build", "-q"), 0)
                exe = self.root / "slots" / "1" / "debug" / ("who.exe" if os.name == "nt" else "who")
                out += subprocess.run([str(exe)], **KW).stdout.strip()
        self.assertEqual(out, "ABAB")

    def test_a_permit_is_given_once(self):
        with mock.patch.object(lanes, "ram_gb", lambda: 16):
            with lanes.permit("x") as n:
                self.assertEqual(n, 1)
                self.assertIsNone(lanes.hold(lanes.slots() / "1.lock"))
            with lanes.permit("x") as n:
                self.assertEqual(n, 1)


if __name__ == "__main__":
    unittest.main()
