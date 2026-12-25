# Siderite Linux quick start

Run in an interactive terminal on a recent Ubuntu, Debian or Fedora machine (x86_64 or ARM64) with curl, Bash and root or sudo access. You need to own Minecraft Java Edition. **Running this command accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA).**

```bash
curl -fsSL https://raw.githubusercontent.com/SideriteMC/Siderite/linux-install/install.sh | bash
```

The installer downloads Siderite v0.1.3, builds its resource preparer and fetches Minecraft 26.3 files directly from Mojang. Allow several minutes on first start. The server runs in the foreground with account verification on and no whitelist. Wait for `Done`, then connect to `SERVER_IP:25565`. Type `stop` to save and exit. Repeat the command to restart.

Files live in `~/SideriteServer` or `/var/lib/siderite/SideriteServer` when installed as root. The installer does not change firewall rules.
