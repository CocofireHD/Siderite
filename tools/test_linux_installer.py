"""Run against the disposable Ubuntu container in test-linux-installer.yml."""
import queue
import subprocess as sp
import sys
import textwrap
import threading

directory = '/var/lib/siderite/SideriteServer-26.4.1'
cmd = 'curl -fsSL https://raw.githubusercontent.com/SideriteMC/Siderite/linux-install/install.sh | bash'


def execute(source, *args):
    sp.run(['docker', 'exec', '-i', '-u', 'siderite', '-w', directory, 'clean', 'python3', '-', *args],
           input=textwrap.dedent(source), text=True, check=True, timeout=180)



def run(mode):
    ready = queue.Queue()
    joined = threading.Event()
    init = """
    export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1 TERM=dumb
    for key in HORIZON_HOME HORIZON_LAUNCHER_HOME XDG_DATA_HOME XDG_CONFIG_HOME; do
      temp=$(mktemp -d)
      if id siderite >/dev/null 2>&1; then
        chown siderite "$temp"
      else
        chmod 1777 "$temp"
      fi
      export "$key=$temp"
    done
    cd "$(mktemp -d)"
    if [[ $2 = online ]]; then
        exec bash -o pipefail -c "$1"
    else
        exec script -qefc "$1" /dev/null
    fi
    """
    print('Running',cmd,mode,flush=True)
    process = sp.Popen(['docker','exec','-i','clean','bash','-ec',init,'test',cmd, mode],
                       stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.STDOUT,
                       text=True, errors='replace')
    def read():
        for line in process.stdout:
            if line.strip() and 'Building [' not in line:
                print(line.rstrip(), flush=True)
            if 'Vanilla41 joined the game' in line:
                joined.set()
            if 'Done (' in line:
                ready.put(True)
        ready.put(False)
    reader = threading.Thread(target=read, daemon=True)
    reader.start()
    try:
        assert ready.get(timeout=5400), 'Installer or server exited before ready'
        execute(r"""
            import sys, json, struct, collections, tomllib
            from pathlib import Path
            sys.path.insert(0, '.setup/source/tools')
            import lab, vanilla_login as vl
            cfg = tomllib.loads(Path('server.toml').read_text())['server']
            online = sys.argv[1] == 'online'
            import subprocess
            head = subprocess.check_output(['git', '-C', '.setup/source', 'rev-parse', 'HEAD'], text=True).strip()
            print('Installed revision:', head)
            assert head == '8e1f69a45234835e5b5873284236fc47cf083eb8'
            assert cfg['online_mode'] is online and not cfg['whitelist']
            assert cfg['port'] == 25565 and cfg['bind'] == ('' if online else '127.0.0.1')
            jar = Path('.setup/minecraft/versions/26.4.1/26.4.1.jar')
            info = lab.version_info(jar)
            assert (info['id'], info['protocol_version'], info['world_version']) == ('26.4.1',779,5141)
            c = vl.Connection('127.0.0.1', 25565)
            c.send(0,lab.varint(779)+vl.string('localhost')+struct.pack('>H',25565)+lab.varint(1))
            c.send(0)
            code, data = c.receive()
            pos, size = lab.parse_varint(data, 0)
            version = json.loads(data[pos:pos+size])['version']
            print('Status:', version, 'online_mode:', online, flush=True)
            assert code == 0 and version['protocol'] == 779 and '26.4.1' in version['name']
            c.sock.close()
            if online:
                c = vl.Connection('127.0.0.1', 25565)
                c.send(0,lab.varint(779)+vl.string('localhost')+struct.pack('>H',25565)+lab.varint(2))
                c.send(0, vl.string('LinuxTest') + lab.offline_uuid('LinuxTest').bytes)
                assert c.receive()[0] == 1, 'Expected authentication challenge'
                c.sock.close()
                print('Online authentication challenge received')
            else:
                assert lab.version_info() == info
                receive = vl.Connection.receive
                packets = collections.Counter()
                def record(c):
                    pid, body = receive(c)
                    packets[pid] += 1
                    if pid == 47:
                        assert len(body) > 20
                    if pid == 33:
                        raise RuntimeError('Disconnected: '+repr(body[:200]))
                    return pid, body
                vl.Connection.receive = record
                vl.join('127.0.0.1',25565,'LinuxTest',20)
                print('Play packets:', packets, flush=True)
                assert packets[51] and packets[47] and packets[74] and packets[46]
        """, mode)
        if mode == 'loopback':
            verify_vanilla(process, joined)
    finally:
        if process.poll() is None:
            if mode == 'online':
                sp.run(['docker','exec','-u','siderite','-w',directory,'clean','./bin/horizon-server','stop'],timeout=150,check=True)
            else:
                print('stop',file=process.stdin,flush=True)
        process.wait(timeout=120)
        reader.join(timeout=10)
    assert process.returncode == 0, process.returncode
    execute("""
        import gzip, struct, sys
        from pathlib import Path
        data = gzip.decompress(Path('world/level.dat').read_bytes())
        assert b'DataVersion'+struct.pack('>i',5141) in data
        print('World saved, DataVersion 5141')
        if sys.argv[1] == 'online':
            # The guest test never exposes a listening port outside the container.
            p = Path('server.toml')
            cfg = p.read_text()
            assert 'bind = ""' in cfg
            p.write_text(cfg.replace('bind = ""','bind = "127.0.0.1"',1)
                         .replace('online_mode = true','online_mode = false',1))
    """,mode)


def verify_vanilla(server, joined):
    # No account data or exposed ports. The repository launcher runs the unmodified
    # Mojang client jar in its official offline developer mode on a virtual display.
    launch = """
    base=$PWD
    export PATH="$base/.setup/jdk/bin:$PATH" LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_DRIVER=x11
    export JAVA_TOOL_OPTIONS="-Drenderpearl.vulkan.allowcpudevice=true" SDL_VIDEO_FORCE_EGL=1
    export GALLIUM_DRIVER=llvmpipe LP_NUM_THREADS=2
    export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1
    for key in HORIZON_HOME HORIZON_LAUNCHER_HOME XDG_DATA_HOME XDG_CONFIG_HOME XDG_RUNTIME_DIR; do
      export "$key=$(mktemp -d)"
    done
    cd "$(mktemp -d)"
    exec xvfb-run -a -s '-screen 0 1280x800x24 +extension GLX +render -noreset' python3 "$base/.setup/source/tools/vanilla_client.py" \\
      --game-dir "$PWD" --assets "$base/.setup/minecraft/assets" --backend vulkan --name Vanilla41 \\
      --width 640 --height 360 --option renderDistance:2 --option maxFps:20 --option enableVsync:false --join 127.0.0.1:25565
    """
    client = sp.Popen(['docker','exec','-u','siderite','-w',directory,'clean','bash','-ec',launch],
                      stdout=sp.PIPE, stderr=sp.STDOUT, text=True, errors='replace')
    reply = queue.Queue()
    ended = threading.Event()
    graphics_failed = threading.Event()
    marker = 'SideriteClientCheck2641'
    def read_client():
        for line in client.stdout:
            print('Vanilla:',line.rstrip(),flush=True)
            if 'Failed to create backend OpenGL' in line:
                graphics_failed.set()
                joined.set()
            if marker in line:
                reply.put(True)
        reply.put(False)
        ended.set()
        joined.set()
    threading.Thread(target=read_client,daemon=True).start()
    try:
        assert joined.wait(220) and not ended.is_set() and not graphics_failed.is_set(), 'Vanilla client did not join'
        assert not ended.wait(20), 'Vanilla exited before the play check'
        print('say ' + marker,file=server.stdin,flush=True)
        assert reply.get(timeout=60), 'No chat received in the 26.4.1 client'
        print('PASS: original Minecraft 26.4.1 joined and received server chat', flush=True)
    finally:
        # Only this disposable container runs a Java client.
        sp.run(['docker','exec','-u','siderite','clean','pkill','-TERM','-x','java'],check=False)
        client.wait(timeout=45)



if __name__ == '__main__':
    run(sys.argv[1])
