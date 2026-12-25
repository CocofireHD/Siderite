<p align="center">
  <img src="launch/siderite.svg" alt="" width="96">
</p>
<h1 align="center">Siderite</h1>
<p align="center">
  A Minecraft Java Edition <strong>26.4.1</strong> dedicated server in Rust.<br>
  Join with the vanilla client. Run the server without a JVM.
</p>
<p align="center">
  <a href="#linux-quick-start">Linux quick start</a> ·
  <a href="#windows-11">Windows 11</a> ·
  <a href="#linux-and-macos">Linux and macOS</a> ·
  <a href="BENCHMARKS.md">Benchmarks</a> ·
  <a href="KNOWN-GAPS.md">Known gaps</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

## Linux quick start

Use a recent Ubuntu, Debian or Fedora host (x86_64 or ARM64) with Bash, curl and
root or sudo access. You need to own Minecraft Java Edition. **Running this
command accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA).**

```bash
curl -fsSL https://raw.githubusercontent.com/SideriteMC/Siderite/linux-install/install.sh | bash
```

The installer builds the server and downloads the required Minecraft 26.4.1
files directly from Mojang. The first build can take a while. When the console
shows `Done`, connect with Java Edition **26.4.1** on `SERVER_IP:25565`.
Account verification is on. There is no whitelist. The installer leaves
your firewall unchanged.

Type `stop` to save and exit. Repeat the command to restart without rebuilding.
Your server lives in `~/SideriteServer-26.4.1`, or in
`/var/lib/siderite/SideriteServer-26.4.1` under the dedicated `siderite`
account if you installed as root. Older installations stay separate. Back up
an old world before opening a copy on 26.4.1. Do not copy old resources.

## Features

Siderite is [CocofireHD](https://github.com/CocofireHD)'s server-focused fork of
[Horizon](https://github.com/horizon-rust/horizon). The Rust engine runs the world. A second
program manages the console, backups, configuration and a local web panel. Players need no
special launcher or client mod.

- **Explore together.** The server queues new terrain as tick times rise and spreads mob spawning
  across worker threads. Check the server with `/tps`, `/tpsbar` and `/ping` in game.
- **Track duplicated items.** The optional [item ledger](docs/antidupe.md) records stack
  identities and warns operators about suspicious copies. It starts disabled.
- **Bring a test world.** This is an early build. Use a copy of your save and keep a separate
  backup. [Known gameplay and compatibility gaps](KNOWN-GAPS.md) include differences from vanilla.
- **Customize the server.** Drop [TOML plugins](examples/plugins/) into `plugins/` for commands,
  chat, rewards, timers and build rules. For custom logic, use the [Rust SDK](docs/plugins.md#rust-plugins).
  Paper, Bukkit and Spigot JARs cannot run here.

## Manual installation

Install Git, [stable Rust](https://rustup.rs/) (1.95 or later) and a JDK 25 with `javac`.
On Windows, install the Visual Studio C++ build tools and Windows SDK if Rust asks for them.
Use a backup copy of any existing world and prepare fresh 26.4.1 resources before upgrading.
Launch your own Minecraft Java Edition 26.4.1 once and have the matching vanilla server JAR ready.
Java is used to prepare the files. No Mojang files are distributed.

### Windows 11

Run these commands in PowerShell. The example uses a new server folder in your user directory.
Replace the JAR path with the location of your 26.4.1 server JAR.

```powershell
git clone --branch siderite-26.4.1 https://github.com/SideriteMC/Siderite.git
Set-Location Siderite
$server = Join-Path $HOME 'SideriteServer'
$bin = Join-Path $server 'bin'
.\install.ps1 -Prefix $server
& "$bin\horizon-prepare.exe" --prepare --root "$PWD" --server-jar "$HOME\Downloads\server.jar" --output "$server\resources"
```

Once preparation succeeds, run the setup wizard. Keep account verification on and add your
Minecraft name to the whitelist.

```powershell
Set-Location $server
.\bin\horizon-server.exe init
.\bin\horizon-server.exe run
```

On later starts, open PowerShell in the server folder and run `.\bin\horizon-server.exe run`.
For a faster development build, add `-Profile fast` to the installer command.

### Create your first plugin

From the server folder, use the plugin CLI installed with the server.

```powershell
.\bin\siderite-plugin.exe new hello
.\bin\siderite-plugin.exe check
```

Start the server and type `/hello` in chat. Edit `plugins/hello.toml`, then use `splugins reload`
in the console. Read the [plugin guide](docs/plugins.md) before installing third-party plugins.
Their configured commands run with console privileges.

### Enable duplicate item alerts

Stop the server and back up the world. In the server folder, open `server.toml` and add
the following section, or edit the existing one. Restart the server and run
`antidupe status` in the console.

```toml
[antidupe]
enabled = true
mode = "alert"
```

By default, the ledger tracks unstackable items. See [tracking options and recovery](docs/antidupe.md)
for tracking valuables, tracing a stack and holding a suspicious item for review.

### Linux and macOS

Run from a terminal with a C/C++ toolchain installed. Replace the server JAR path as needed.

```sh
git clone --branch siderite-26.4.1 https://github.com/SideriteMC/Siderite.git
cd Siderite
server="$HOME/SideriteServer"
PREFIX="$server" bash ./install.sh
"$server/bin/horizon-prepare" --prepare --root "$PWD" --server-jar "$HOME/Downloads/server.jar" --output "$server/resources"
cd "$server"
./bin/horizon-server init
./bin/horizon-server run
```

For a headless host, prepare the files on your desktop and copy the resulting `resources`
directory to the server folder. Build the two runtime programs for the host's operating system.

## Join and manage

1. Wait for `Done` in the console. Open **Multiplayer → Direct Connection** in Minecraft 26.4.1 and
   connect to `localhost:25565` on the same PC, or enter the host's address and configured port.
2. In the console, type `list` to check who joined. Type `stop` to save and shut down.
3. From another terminal in the server folder, use `bin/horizon-server status`,
   `bin/horizon-server backup` or `bin/horizon-server panel`. Keep the panel on loopback.
   On Windows use `.\bin\horizon-server.exe` followed by the same command.

The server writes `server.toml` on first setup. Use the [hosting reference](docs/hosting.md)
for configuration and the [Dockerfile](packaging/server/Dockerfile) or
[Pterodactyl egg](packaging/server/pterodactyl-egg-standalone.json) for hosting.
Upstream's download commands install Horizon. To update a source install of Siderite,
back up, stop the server, update this checkout and rerun the installer with the same prefix.

[Report a bug](https://github.com/SideriteMC/Siderite/issues) with your build, client version,
steps to reproduce and relevant logs. Remove tokens, addresses and personal information first.

## Credits and license

Built on the work of the [Horizon Team and contributors](https://github.com/horizon-rust/horizon/graphs/contributors).
See [NOTICE.md](NOTICE.md), the [LGPL-3.0-or-later license](LICENSE),
[earlier MIT-licensed work](LICENSES/MIT.txt) and [third-party notices](THIRD_PARTY_NOTICES.md).

Siderite is an independent fork. It is not affiliated with or supported by the Horizon Team.
NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.
Minecraft is a trademark of Mojang Synergies AB.
