# Security policy

## Supported versions

The latest release, and `main`, are supported. Older releases get no fixes; upgrade.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately with GitHub's private vulnerability
reporting:

<https://github.com/CocofireHD/Siderite/security/advisories/new>

If that page is unavailable, contact the maintainer, **CocofireHD**, through GitHub
(<https://github.com/CocofireHD>).

Please include: what you found, how to reproduce it, the version or commit, and any logs - with
tokens, player IPs and the server folder removed.

## What is in scope

- `horizon-server`: the web panel, the control API, RCON, the GS4 query, vanilla's management
  protocol, the update check/install, backups and restore, and player authentication (online mode,
  Velocity forwarding, the whitelist and ban lists).
- The engine: crashes, memory-safety problems, and authentication/parity bugs that let a player
  cheat or crash the server.
- The install scripts and packaging (Dockerfile, Pterodactyl egg, AMP template, service units).

## What is not in scope

- Gameplay exploits vanilla Minecraft 26.3 shares: report those to Mojang.
- Anything that needs the panel or API deliberately exposed to the open internet. The docs say not
  to do that (`docs/hosting.md`); the panel has no passwords by design and the API is guarded by a
  token.
- Third-party mods you installed (native mods run unsandboxed).

## What we do

We aim to answer within a week, and to publish a fix and a GitHub security advisory for confirmed
issues, crediting the reporter unless they prefer otherwise. Since this is a fork of
[Horizon](https://github.com/horizon-rust/horizon), a confirmed issue is also reported upstream.
