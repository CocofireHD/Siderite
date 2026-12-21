"""Exercise plugin commands, live reload, a real login and optional Rust plugins in a scratch server."""
import argparse
import os
from pathlib import Path
import queue
import shutil
import socket
import subprocess
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
EXE = ".exe" if os.name == "nt" else ""
PROBE = """api = 1
id = "probe"
version = "1.0.0"

[[events]]
on = "join"
action.run = ["execute as {uuid} run give @s minecraft:bread 1"]
action.broadcast = "JOIN-PROBE {player}"

[[commands]]
name = "pluginprobe"
action.reply = "PROBE-ONE"
"""


def run(args, game):
    env = dict(os.environ, HORIZON_LAUNCHER_NO_SELF_UPDATE="1", HORIZON_NO_AUDIO="1")
    for key in ("HORIZON_HOME", "HORIZON_LAUNCHER_HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"):
        env[key] = tempfile.mkdtemp(dir=game, prefix=key)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    (game / "eula.txt").write_text("eula=true\n", encoding="ascii")
    (game / "server.properties").write_text(
        f"server-ip=127.0.0.1\nserver-port={port}\nonline-mode=false\nenforce-secure-profile=false\n"
        "level-type=minecraft\\:flat\nlevel-seed=42\ngenerate-structures=false\ngamemode=creative\n"
        'generator-settings={"layers":[{"block":"minecraft:bedrock","height":1}],'
        '"biome":"minecraft:plains"}\nwhite-list=false\n'
        "view-distance=2\nsimulation-distance=2\nmax-players=2\npause-when-empty-seconds=-1\n",
        encoding="ascii")
    plugins = game / "plugins"
    shutil.copytree(ROOT / "examples/plugins", plugins)
    probe = plugins / "probe.toml"
    probe.write_text(PROBE, encoding="utf-8")
    cmd = [args.engine.resolve(), "--game-dir", game, "--resources", args.resources.resolve(),
           "--dedicated", "--nogui"]
    proc = subprocess.Popen(cmd, cwd=game, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    lines = queue.Queue()

    def read():
        for line in proc.stdout:
            lines.put(line.rstrip())
        lines.put(None)

    threading.Thread(target=read, daemon=True).start()

    def expect(needle, command=None, timeout=90):
        if command:
            print(">", command, flush=True)
            print(command, file=proc.stdin, flush=True)
        end = time.monotonic() + timeout
        while True:
            try:
                line = lines.get(timeout=max(0, end - time.monotonic()))
            except queue.Empty:
                raise RuntimeError(f"server timed out waiting for {needle!r}") from None
            if line is None:
                raise RuntimeError(f"server exited before {needle!r}")
            print(line, flush=True)
            if needle in line:
                return

    try:
        expect("Done (", timeout=300)
        expect("welcome 1.0.0", "splugins")
        expect("Respect other players", "guide")
        expect("PROBE-ONE", "pluginprobe")
        probe.write_text("api = 999\n", encoding="utf-8")
        expect("Previous rules remain active", "splugins reload")
        expect("PROBE-ONE", "pluginprobe")
        probe.write_text(PROBE.replace("PROBE-ONE", "PROBE-TWO").replace("pluginprobe", "newprobe")
                         + '\n[[events]]\non="timer"\nevery_ticks=20\naction.broadcast="TIMER-PROBE"\n',
                         encoding="utf-8")
        expect("welcome 1.0.0", "splugins reload")
        expect("TIMER-PROBE")
        expect("PROBE-TWO", "newprobe")
        for plugin in args.native:
            expect(f"{plugin} #1", plugin)
            expect(f"{plugin} #2", plugin)
        if args.bots:
            subprocess.run([args.bots.resolve(), "--server", f"127.0.0.1:{port}", "--bots", "1",
                            "--behaviour", "idle", "--seconds", "4", "--view-distance", "2"],
                           cwd=game, env=env, timeout=90, check=True)
            expect("JOIN-PROBE Bot0")
        print("stop", file=proc.stdin, flush=True)
        if proc.wait(timeout=120):
            raise RuntimeError("server did not stop cleanly")
    finally:
        if proc.poll() is None:
            try:
                print("stop", file=proc.stdin, flush=True)
                proc.wait(timeout=45)
            except (OSError, subprocess.TimeoutExpired):
                proc.kill()
                proc.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, default=ROOT / "target/debug" / ("horizon-client" + EXE))
    parser.add_argument("--resources", type=Path, default=ROOT / ".local/horizon-client/26.3")
    parser.add_argument("--bots", type=Path)
    parser.add_argument("--native", nargs="*", default=[])
    with tempfile.TemporaryDirectory(prefix="siderite-plugin-", ignore_cleanup_errors=True) as scratch:
        run(parser.parse_args(), Path(scratch))
    print("Siderite plugin smoke test passed")
