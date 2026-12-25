#!/usr/bin/env bash
# Run the complete function only after bash has received the whole installer.
bootstrap() {
    set -euo pipefail
    umask 077
    case "$(uname -sm)" in
        "Linux x86_64") arch=x86_64; java_arch=x64
            digest=bbccb81535eea067a9182244dd67f890742ba776cb0e40cf18afbf1c92401a4e ;;
        "Linux aarch64") arch=aarch64; java_arch=aarch64
            digest=bd24149a8288bf82fabfb728f971157dc01fa999246821e1b996b1ebef32fbc5 ;;
        *) echo "Requires Linux x86_64 or ARM64." >&2; exit 1 ;;
    esac
    if (( EUID == 0 )); then
        if ! id siderite >/dev/null 2>&1; then
            useradd --system --create-home --home-dir /var/lib/siderite --shell /usr/sbin/nologin siderite
        fi
        install_deps
        exec runuser -u siderite -- env SIDERITE_DEPS_READY=1 bash -c "$(declare -f bootstrap download); bootstrap" </dev/tty
    fi
    dir="$HOME/SideriteServer"
    mkdir -p "$dir"
    cd "$dir"
    if [[ ! -f .siderite-0.1.3 ]]; then
        if [[ -e server.toml || -e world || -e resources ]]; then
            echo "Existing server in $dir. Refusing to overwrite it." >&2
            exit 1
        fi
        echo "Siderite v0.1.3 • Minecraft Java 26.3 • $dir"
        echo "By installing you agree to https://aka.ms/MinecraftEULA"
        echo "Only continue if you own Minecraft Java Edition."
        if [[ -z ${SIDERITE_DEPS_READY:-} ]]; then install_deps; fi
        mkdir -p .setup
        cd .setup
        download server.tgz "$digest" "https://github.com/SideriteMC/Siderite/releases/download/v0.1.3/siderite-server-linux-$arch.tar.gz"
        tar -xzf server.tgz horizon-server horizon-engine
        install -m 755 horizon-server horizon-engine ..
        download source.tgz 4ecf810d0e13cb88d2017fa0962313f0cf4bf5f9c6769a1aaec8422f0b54d0cc \
            https://codeload.github.com/SideriteMC/Siderite/tar.gz/7206f1926728d51bf291badb630b39626a58f1b9
        mkdir -p source
        tar -xzf source.tgz --strip-components=1 -C source
        if ! javac -version 2>&1 | grep -Eq '^javac 25([.]|$)'; then
            api="https://api.adoptium.net/v3/assets/latest/25/hotspot?architecture=$java_arch&image_type=jdk&os=linux&vendor=eclipse"
            curl -fsSL --retry 4 "$api" -o java.json
            read -r hash url < <(python3 -c 'import json; p=json.load(open("java.json"))[0]["binary"]["package"]; print(p["checksum"],p["link"])')
            download java.tgz "$hash" "$url"
            mkdir -p jdk
            tar -xzf java.tgz --strip-components=1 -C jdk
            export JAVA_HOME="$PWD/jdk" PATH="$PWD/jdk/bin:$PATH"
        fi
        export RUSTUP_HOME="$PWD/rustup" CARGO_HOME="$PWD/cargo"
        export PATH="$CARGO_HOME/bin:$PATH"
        if [[ ! -x "$CARGO_HOME/bin/cargo" ]]; then
            curl -fsSL --retry 4 https://sh.rustup.rs -o rustup.sh
            sh rustup.sh -y --no-modify-path --profile minimal --default-toolchain stable
        fi
        (cd source && cargo build --locked -j 2 -p horizon-prepare)
        python3 - <<'PY'
import concurrent.futures, hashlib, json, subprocess
from pathlib import Path

def fetch(path, info):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    def valid(p):
        return p.is_file() and hashlib.sha1(p.read_bytes()).hexdigest() == info["sha1"]
    if not valid(path):
        tmp = path.with_name(path.name + ".part")
        subprocess.run(["curl", "-fsSL", "--retry", "4", "--connect-timeout", "20",
                        "--proto", "=https", "-o", str(tmp), info["url"]], check=True)
        if not valid(tmp):
            raise RuntimeError("Checksum mismatch for " + str(path))
        tmp.replace(path)
    return path

pin = "11f1aefe473eefba0af62e3286c33b692807b2eb"
base = Path("minecraft/versions/26.3/26.3")
meta = json.loads(fetch(str(base)+".json", dict(sha1=pin,
    url=f"https://piston-meta.mojang.com/v1/packages/{pin}/26.3.json")).read_bytes())
jobs = {str(base)+".jar": meta["downloads"]["client"], "server.jar": meta["downloads"]["server"]}
for lib in meta["libraries"]:
    a = lib["downloads"]["artifact"]
    if "natives-windows" not in a["path"] and "natives-macos" not in a["path"]:
        jobs["minecraft/libraries/"+a["path"]] = a
idx = meta["assetIndex"]
assets = json.loads(fetch("minecraft/assets/indexes/"+idx["id"]+".json", idx).read_bytes())
for name, obj in assets["objects"].items():
    if name.startswith(("minecraft/font/", "minecraft/textures/")):
        h = obj["hash"]
        key = h[:2]+"/"+h
        jobs["minecraft/assets/objects/"+key] = dict(sha1=h, url="https://resources.download.minecraft.net/"+key)
print(f"Checking {len(jobs)} Minecraft files...", flush=True)
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    list(pool.map(fetch, jobs.keys(), jobs.values()))
PY
        source/target/debug/horizon-prepare --prepare --root "$PWD/source" \
            --minecraft-dir "$PWD/minecraft" --server-jar "$PWD/server.jar" --output "$PWD/prepared"
        test -s prepared/registries.json
        mv prepared ../resources
        cd ..
        touch .siderite-0.1.3
    fi
    if [[ ! -f server.toml ]]; then
        ./horizon-server init --eula --yes --no-whitelist
    fi
    echo "Starting Siderite in $dir (TCP 25565). Type stop to save and exit."
    exec ./horizon-server run </dev/tty
}

download() {
    if ! echo "$2  $1" | sha256sum -c --status; then
        curl --proto '=https' -fSL --retry 4 "$3" -o "$1.part"
        echo "$2  $1.part" | sha256sum -c -
        mv "$1.part" "$1"
    fi
}

install_deps() {
    local sudo_cmd=()
    if (( EUID != 0 )); then sudo_cmd=(sudo); fi
    if command -v apt-get >/dev/null; then
        "${sudo_cmd[@]}" apt-get update
        "${sudo_cmd[@]}" env DEBIAN_FRONTEND=noninteractive apt-get install -y \
            ca-certificates curl python3 build-essential tar gzip fontconfig libstdc++6 util-linux
    elif command -v dnf >/dev/null; then
        "${sudo_cmd[@]}" dnf install -y ca-certificates python3 gcc gcc-c++ tar gzip fontconfig util-linux
    else
        echo "Use a recent Debian, Ubuntu or Fedora host." >&2
        exit 1
    fi
}

bootstrap
