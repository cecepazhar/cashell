# CAShell — Phase 1 launch checklist and Phase 2 backlog

Phase 1 = ship v2.1.0 for Linux. Everything else waits in Phase 2.
Keep it light: a Phase 2 item never blocks Phase 1.

## Phase 1 — must be true on launch day

Verified in the repo at v2.1.0 (445 tests pass, clippy clean, daemon starts, `/api/health` ok):

- [x] Cockpit tabs: Dashboard, Server, Container, Uptime, Analytics, Topology, CRON, Log, Terminal, AI, Setting, About
- [x] `cashell backup create | list | restore`, `cashell config export | import`
- [x] License check is shape-only; GCC decides (Founder `CAAA…` keys accepted)
- [x] Server login/host validated; `ssh` always gets `--` before the destination (profile import can no longer inject ssh options)
- [x] AI operator: reads run, writes wait for y/n and are audit-logged
- [x] English-only UI and CLI text
- [x] No secrets or token patterns in tracked files

Owner actions (cannot be done from the repo):

- [ ] Build from `main`, check `cashell --version` prints 2.1.0, upload `cashell-linux-x86_64` and `cashell-linux-aarch64` to `https://cashell.fathforce.com/releases/` (files exist today but their version is unverified)
- [ ] Publish `sha256sum` files next to each binary
- [ ] Tag `v2.1.0` and create the GitHub release (latest is still v1.0.5; no v2.1.0 tag)
- [ ] Rotate the Founder key whose first 12 characters were committed in `7b33b06` / `ea69684` (public repo history keeps it)
- [ ] Activate a real `CAAA…` key once in the Cockpit (Get Pro modal) and confirm Pro turns on
- [ ] Smoke-test Server tab against one real server (add, confirm host key, probe)
- [ ] Site installer advertises macOS but `releases/cashell-darwin-*` return 404: say "Linux only" or upload darwin builds

## Phase 2 — backlog

Release and supply chain
- Unify `install.sh` (repo) and the site installer (it points at the dead `cashell.fath.my.id`); verify sha256 before install
- macOS and Windows builds with QA
- `cargo audit` / `cargo deny` in CI
- Use `StrictHostKeyChecking` consistently (daemon prober still uses `accept-new`)

Product
- Container actions on remote servers; run container actions off the UI thread (restart freezes the UI ~10 s)
- Pet XP from real events (successful deploy, recovered incident, backup) instead of only Feed/Train
- Analytics: tracker script URL template still points to `127.0.0.1:8090`; test with real visits
- Uptime: end-to-end test of the Telegram down alert
- Terminal: mouse selection and copy
- AI operator: remote container tools, deploy and domain tools, optional auto-run
- Decide whether multi-server fleet is Pro (docs say Pro, code does not gate it)
- Privacy mode: full-screen check with a real Pro license
- Optional Indonesian language pack (English stays default)

Housekeeping
- Delete merged remote branch `perf/uptime-analytics-cockpit` and old `stash@{0}`
- Re-measure the RAM numbers in README (they are from 2.1.0-rc1)
