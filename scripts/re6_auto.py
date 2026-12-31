#!/usr/bin/env python3
"""Drive the native game window from a scenario (auto_scenarios.py or JSON).

Steps are dicts:
  {"wait": seconds}                     sleep
  {"wait_window": timeout}              wait for the game window and focus it
  {"boot_to_menu": true, "timeout": s}  press Return until the main menu page 0 appears in the trace log
  {"key": "Return", "hold": 0.45, "after": 1.5}
  {"key_down": ...} / {"key_up": ...}
  {"wait_log": {...fields...}, "timeout": s}   wait for a JSONL record with those values
  {"return_to_main": true, "timeout": s}  press Escape until main menu; retries with Return if a modal swallows it
  {"shot": "label"}                     screenshot to <log>.shots/NN-label.png
  {"focus": true}                       focus the game window
Optional env: RE6_AUTO_WINDOW (default "RESIDENT EVIL 6").
"""
import argparse
import json
import os
import subprocess
import sys
import time

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)


class Driver:
    def __init__(self, display, log, window):
        self.display = display
        self.log = log
        self.window_name = window
        self.win = None
        self.shots = os.path.splitext(log)[0] + ".shots"
        os.makedirs(self.shots, exist_ok=True)
        self.shot_n = 0
        self.env = dict(os.environ, DISPLAY=display)

    def xdo(self, *args):
        return subprocess.run(["xdotool", *map(str, args)], env=self.env,
                              capture_output=True, text=True, timeout=15).stdout.strip()

    def find_window(self):
        out = self.xdo("search", "--onlyvisible", "--name", self.window_name)
        if out:
            self.win = out.splitlines()[0]
        return self.win

    def focus(self):
        if not self.win and not self.find_window():
            return False
        subprocess.run(["xdotool", "windowfocus", "--sync", self.win], env=self.env,
                       capture_output=True, timeout=15)
        return True

    def wait_window(self, timeout=90):
        deadline = time.time() + timeout
        while time.time() < deadline:
            if self.find_window():
                self.focus()
                print("[auto] window", self.win)
                return
            time.sleep(0.5)
        raise TimeoutError("game window %r did not appear" % self.window_name)

    def records(self):
        if not os.path.exists(self.log):
            return []
        out = []
        with open(self.log, "r", errors="replace") as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue
                try:
                    out.append(json.loads(line))
                except json.JSONDecodeError:
                    pass
        return out

    def match(self, match):
        for rec in self.records():
            if all(str(rec.get(k)) == str(v) for k, v in match.items()):
                return rec
        return None

    def wait_log(self, match, timeout=30):
        deadline = time.time() + timeout
        while time.time() < deadline:
            rec = self.match(match)
            if rec:
                print("[auto] log", json.dumps(rec, separators=(",", ":")))
                return rec
            time.sleep(0.2)
        tail = self.records()[-8:]
        raise TimeoutError("no log record matching %r in %s; tail=%s" % (match, self.log, tail))

    def menu_records(self):
        return [r for r in self.records() if r.get("auto") == "menu"]

    def last_menu(self):
        recs = self.menu_records()
        return recs[-1] if recs else None

    def return_to_main(self, timeout=25):
        deadline = time.time() + timeout
        stuck = 0
        while time.time() < deadline:
            rec = self.last_menu()
            if rec and rec.get("page") == 0 and rec.get("id_mode") == 0:
                time.sleep(0.6)
                return rec
            before = len(self.menu_records())
            self.key("Escape", hold=0.35, after=1.1)
            if len(self.menu_records()) == before:
                # A modal (e.g. "Save successful. OK") swallowed Escape; dismiss it with OK.
                stuck += 1
                if stuck > 4:
                    raise TimeoutError("return_to_main stuck on modal: %r" % (self.last_menu(),))
                self.key("Return", hold=0.35, after=1.2)
            else:
                stuck = 0
        raise TimeoutError("return_to_main timed out; last menu %r" % (self.last_menu(),))

    def key(self, name, hold=0.45, after=1.5):
        self.focus()
        subprocess.run(["xdotool", "keydown", name], env=self.env, check=True, timeout=10)
        time.sleep(hold)
        subprocess.run(["xdotool", "keyup", name], env=self.env, check=True, timeout=10)
        time.sleep(after)

    def shot(self, label):
        self.shot_n += 1
        path = os.path.join(self.shots, "%02d-%s.png" % (self.shot_n, label))
        subprocess.run(["scrot", path], env=self.env, check=True, timeout=15)
        print("[auto] shot", path)
        return path

    def boot_to_menu(self, timeout=240):
        self.wait_window()
        deadline = time.time() + timeout
        while time.time() < deadline:
            rec = self.match({"auto": "menu", "page": 0})
            if rec:
                print("[auto] main menu reached", json.dumps(rec, separators=(",", ":")))
                time.sleep(1.0)
                return
            self.key("Return", hold=0.45, after=1.8)
        raise TimeoutError("timed out waiting for main menu page 0 in trace log")

    def run(self, steps):
        for i, step in enumerate(steps):
            if "wait" in step:
                time.sleep(float(step["wait"]))
            elif "wait_window" in step:
                self.wait_window(float(step["wait_window"]))
            elif step.get("boot_to_menu"):
                self.boot_to_menu(float(step.get("timeout", 240)))
            elif "key" in step:
                self.key(step["key"], float(step.get("hold", 0.45)), float(step.get("after", 1.5)))
            elif "key_down" in step:
                self.focus()
                self.xdo("keydown", step["key_down"])
                time.sleep(float(step.get("after", 0.0)))
            elif "key_up" in step:
                self.focus()
                self.xdo("keyup", step["key_up"])
                time.sleep(float(step.get("after", 0.0)))
            elif "wait_log" in step:
                self.wait_log(step["wait_log"], float(step.get("timeout", 30)))
            elif step.get("return_to_main"):
                self.return_to_main(float(step.get("timeout", 25)))
            elif "shot" in step:
                self.shot(step["shot"])
            elif step.get("focus"):
                self.focus()
            else:
                raise ValueError("unknown scenario step: %r" % (step,))


def load_scenario(name):
    if os.path.exists(name):
        if name.endswith(".json"):
            return json.load(open(name))
        raise ValueError("scenario path must be a .json file or a key in auto_scenarios.py")
    from auto_scenarios import SCENARIOS
    if name not in SCENARIOS:
        raise SystemExit("unknown scenario %r (have: %s)" % (name, ", ".join(sorted(SCENARIOS))))
    return SCENARIOS[name]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scenario", required=True)
    ap.add_argument("--display", default=os.environ.get("DISPLAY", ":98"))
    ap.add_argument("--log", default="/tmp/re6-auto-trace.jsonl")
    ap.add_argument("--window", default=os.environ.get("RE6_AUTO_WINDOW", "RESIDENT EVIL 6"))
    args = ap.parse_args()
    scenario = load_scenario(args.scenario)
    driver = Driver(args.display, args.log, args.window)
    try:
        driver.run(scenario.get("steps", scenario if isinstance(scenario, list) else []))
    except Exception as error:
        print("[auto] FAILED:", error, file=sys.stderr)
        try:
            driver.shot("FAIL")
        except Exception:
            pass
        sys.exit(1)
    print("[auto] scenario done; shots:", driver.shots)


if __name__ == "__main__":
    main()
