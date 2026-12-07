# Launch video: script, shots and recording commands

A ~75 second launch video. It is written to be recorded from a terminal and a game
window with OBS (or any screen recorder); the narration can be your voice, or the title
cards alone.

## Before recording

```sh
# A clean, fast demo: the server folder with prepared 26.3 resources
mkdir demo && cd demo
horizon-server init --eula --world demo --port 25565 --offline --no-whitelist --yes
horizon-bots --server 127.0.0.1:25565 --bots 0 --help   # (bots are a dev tool, not shipped)
# Have a Minecraft 26.3 client ready to join 127.0.0.1:25565.
```

## Shots

| Time | Shot | What to show |
| --- | --- | --- |
| 0:00-0:06 | Title card | **SIDERITE** - "A Minecraft 26.3 server in Rust." on a dark background, the logo (assets/logo.svg) centred. |
| 0:06-0:14 | Terminal | `horizon-server --help` scrolls; cut to `horizon-server status` showing `Running, up 2 s` and `TPS 20.0`. |
| 0:14-0:20 | Terminal | `ls` of the server folder: `server.toml`, `world/`, `logs/` - "One config file. One program." |
| 0:20-0:32 | Game | Join `127.0.0.1:25565` in a 26.3 client; walk around spawn; open the pause menu and show the ping. |
| 0:32-0:42 | Terminal | `horizon-server status` with a few players: TPS 20.0, MSPT, RAM. Zoom on the RAM line. |
| 0:42-0:52 | Game | A quick build / redstone / mob shot, then `/backup` or the web panel (`horizon-server panel`) in a browser: TPS graph, players, console. |
| 0:52-1:04 | Terminal | `horizon-server stop` - "saves first"; `horizon-server backups` lists the backup; `horizon-server restore --yes` restores it. |
| 1:04-1:12 | Title card | "github.com/CocofireHD/Siderite" - "Build from source: install.sh" - "Own Minecraft copy required." |
| 1:12-1:15 | Legal card | "Not affiliated with Mojang Studios, Microsoft or the Horizon Team. Not a Paper/Bukkit server." |

## Narration (about 170 words)

> Minecraft 26.3, rewritten from scratch in Rust - now as a dedicated server.
> This is Siderite: one native program, no Java, no launcher.
>
> Start it with one command. `horizon-server init` asks five questions and writes one
> config file - the EULA, the world, the port, who may join. Then `horizon-server run`.
>
> It speaks the vanilla protocol: join with a normal 26.3 client. It holds twenty ticks
> per second with a handful of players in a few hundred megabytes of RAM - where a Java
> server wants gigabytes.
>
> You get a console, a web panel, a control API, RCON, query, backups and restore, a
> Pterodactyl egg and a Dockerfile - and you can put it behind a proxy.
>
> It is a fork of Horizon, the open-source Rust Minecraft, under the LGPL, and it is
> early: read the known gaps before you host anything important. It is not a
> Paper replacement - Java plugins do not run - but it is a fast, small server you can
> actually understand.
>
> Siderite. github dot com slash CocofireHD slash Siderite. Bring your own
> Minecraft.

## Where to post it

See `launch/announcement.md` for the text of each post.
