# Launch checklist

What is done and what is left before announcing Siderite.

## Done

- [x] Public repository: https://github.com/CocofireHD/Siderite
- [x] `README.md`: what it is, requirements, setup, honest limits
- [x] `NOTICE.md` (LGPL attribution), `SECURITY.md`, `CODE_OF_CONDUCT.md`
- [x] `KNOWN-GAPS.md`, `CHANGELOG.md`
- [x] Install scripts, Dockerfile, Pterodactyl egg, AMP template, service install
- [x] Issue forms, PR labeler, labels, Discussions, branch protection
- [x] Release `v0.1.0`
- [x] `BENCHMARKS.md` with measured numbers and how to reproduce

## Before the first post

- [ ] Attach the Linux binaries to the release (CI artifact: `siderite-server-linux-x86_64.tar.gz`)
- [ ] Record the launch video (`launch/video-script.md`) and upload it
- [ ] Create a Discord server (if you want one) and put its invite in `README.md`
- [ ] Check the repository's social preview in Settings → General. The logo is in `launch/siderite.svg`.
- [ ] Publish the tested code and confirm the Windows setup instructions work from a clean clone before sharing the X post.
- [ ] Pin an issue or discussion with "read KNOWN-GAPS.md before reporting"
- [ ] Confirm `horizon-server --version` on the release build says something meaningful
- [ ] Read the post once more: does it say "own Minecraft copy", "no Java plugins", "early"?

## Launch day

- [ ] Post the GitHub release announcement (Discord, then Reddit r/admincraft, then HN)
- [ ] Reply to every question the same day; link the docs instead of re-explaining
- [ ] Triage incoming issues: `needs-info` (no version or logs), `needs-repro`, `parity`
      (with a vanilla reference), `crash`
- [ ] Watch the CI runs on PRs; keep `main` green
- [ ] Thank the first contributors, and review PRs kindly - the mod API is the pitch

## First week

- [ ] A "good first issue" or two for newcomers
- [ ] Write down every recurring question and fix it in the docs
- [ ] Publish a patch release with what the reports found
- [ ] Check the license files are still intact in the release archives

## After

- [ ] Keep `BENCHMARKS.md` current: rerun `tools/server_bench.py` each release on the
      same machine
- [ ] A roadmap discussion with what the community asks for most
- [ ] Report confirmed engine bugs upstream to horizon-rust/horizon as well
