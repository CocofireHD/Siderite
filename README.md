<p align="center">
  <img src="launch/siderite.svg" alt="" width="96">
</p>
<h1 align="center">Siderite</h1>
<p align="center">
  A Minecraft Java Edition <strong>26.3</strong> dedicated server in Rust.<br>
  Join with the vanilla client. Run the server without a JVM.
</p>
<p align="center">
  <a href="#windows-11">Windows 11</a> ·
  <a href="#linux-and-macos">Linux and macOS</a> ·
  <a href="BENCHMARKS.md">Benchmarks</a> ·
  <a href="KNOWN-GAPS.md">Known gaps</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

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
- **Check your plugins.** Paper, Bukkit and Spigot plugins cannot run here.

## 50 bots on a desktop

[![Siderite averaged 16.9 ms per tick across three local runs with 50 bots](launch/siderite-benchmark.png)](BENCHMARKS.md)

The bots explored, walked and idled in fresh worlds on a Ryzen 5 7600X. A separate
90-second profile stayed under 50 ms for all 1,800 ticks. Two exploration bots still
needed repeated movement corrections. [See the samples and reproduce the test](BENCHMARKS.md).

## Before you start

Install Git, [stable Rust](https://rustup.rs/) (1.95 or later) and a JDK 25 with `javac`.
On Windows, install the Visual Studio C++ build tools and Windows SDK if Rust asks for them.
Launch your own Minecraft Java Edition 26.3 once and have the matching vanilla server JAR ready.
Java is used to prepare the files. No Mojang files are distributed.

### Windows 11

Run these commands in PowerShell. The example uses a new server folder in your user directory.
Replace the JAR path with the location of your 26.3 server JAR.

```powershell
git clone https://github.com/CocofireHD/Siderite.git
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
git clone https://github.com/CocofireHD/Siderite.git
cd Siderite
server="$HOME/SideriteServer"
PREFIX="$server" sh ./install.sh
"$server/bin/horizon-prepare" --prepare --root "$PWD" --server-jar "$HOME/Downloads/server.jar" --output "$server/resources"
cd "$server"
./bin/horizon-server init
./bin/horizon-server run
```

For a headless host, prepare the files on your desktop and copy the resulting `resources`
directory to the server folder. Build the two runtime programs for the host's operating system.

## Join and manage

1. Wait for `Done` in the console. Open **Multiplayer → Direct Connection** in Minecraft 26.3 and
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

[Report a bug](https://github.com/CocofireHD/Siderite/issues) with your build, client version,
steps to reproduce and relevant logs. Remove tokens, addresses and personal information first.

## Credits and license

Built on the work of the [Horizon Team and contributors](https://github.com/horizon-rust/horizon/graphs/contributors).
See [NOTICE.md](NOTICE.md), the [LGPL-3.0-or-later license](LICENSE),
[earlier MIT-licensed work](LICENSES/MIT.txt) and [third-party notices](THIRD_PARTY_NOTICES.md).

Siderite is an independent fork. It is not affiliated with or supported by the Horizon Team.
NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.
Minecraft is a trademark of Mojang Synergies AB.
