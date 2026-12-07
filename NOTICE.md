# Notice and attribution

This repository is a **fork of Horizon** (<https://github.com/horizon-rust/horizon>), a Minecraft:
Java Edition 26.3 reimplementation in Rust by the **Horizon Team** and its contributors.

- All original code is by the Horizon Team and contributors, licensed under
  **LGPL-3.0-or-later** (see `LICENSE`). Third-party components and their licenses are listed in
  `THIRD_PARTY_NOTICES.md` and `LICENSES/`.
- This fork is maintained by **CocofireHD** and published as **Siderite**. Its changes: the build is
  trimmed to the dedicated server, the desktop launcher and client packaging are left out, and
  server packaging and documentation are added (`README.md`, `install.sh`, `install.ps1`,
  `BENCHMARKS.md`, CI). The binaries keep their engine names, `horizon-server` and
  `horizon-engine`.
- This is an **unofficial** build. It is not affiliated with, endorsed by, or supported by the
  Horizon Team, Mojang Studios, or Microsoft.
- **No files of Mojang's are distributed here.** The server requires your own licensed copy of
  Minecraft: Java Edition 26.3. Minecraft is a trademark of Mojang Studios.

If you distribute binaries built from this repository, keep this notice, the `LICENSE` and the
`THIRD_PARTY_NOTICES.md` with them, and publish the corresponding source as LGPL-3.0 requires.
