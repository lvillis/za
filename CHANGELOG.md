## [0.1.111] - 2026-12-02

### 🚀 Features

- *(tool)* Resume interrupted downloads with a bounded checkpoint cache
## [0.1.110] - 2026-11-22

### 🐛 Bug Fixes

- Suppress terminal key echo during progress and monitoring
- *(tool)* Preserve line breaks in final results after terminal resize

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.110
## [0.1.109] - 2026-11-19

### 🐛 Bug Fixes

- *(tool)* Prevent duplicate progress lines during updates and retries

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.109
## [0.1.108] - 2026-11-18

### 🚀 Features

- *(tool)* Show remaining checks and flag partial update failures

### 🐛 Bug Fixes

- *(codex)* Prefer system tokei for tmux LOC with a built-in fallback

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.108
## [0.1.107] - 2026-11-17

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.107
## [0.1.106] - 2026-11-17

### ⚙️ Miscellaneous Tasks

- *(ci)* Update
- Release za version 0.1.106
## [0.1.105] - 2026-11-17

### ⚙️ Miscellaneous Tasks

- Update
- Release za version 0.1.105
## [0.1.104] - 2026-09-30

### 🐛 Bug Fixes

- *(tool)* Bypass version cache for installs and updates

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.104
## [0.1.103] - 2026-09-29

### 🚀 Features

- *(tool)* Add quayside

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.103
## [0.1.102] - 2026-09-29

### 🐛 Bug Fixes

- *(tool)* Keep retries within per-tool progress rows

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.102
## [0.1.101] - 2026-09-25

### 🐛 Bug Fixes

- *(tool)* Handle large release metadata and repository redirects

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.101
## [0.1.100] - 2026-09-22

### 🚀 Features

- [**breaking**] Remove ai, gen, and diff commands

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.100
## [0.1.99] - 2026-09-21

### 🚀 Features

- Add agent-browser

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.99
## [0.1.98] - 2026-08-03

### 🚀 Features

- *(tool)* Add yazi release management

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.98
## [0.1.97] - 2026-07-13

### 🐛 Bug Fixes

- *(tool)* Prevent invalid updates and package validation failures

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.97
## [0.1.96] - 2026-07-10

### 🚀 Features

- *(deps)* Harden dependency and action auditing

### 🐛 Bug Fixes

- *(cli)* [**breaking**] Harden process and scripting contracts

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.96
## [0.1.95] - 2026-07-10

### 🚀 Features

- *(tool)* Install complete Codex release package

### 🚜 Refactor

- *(tool)* Simplify package doctor validation

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.95
## [0.1.94] - 2026-06-24

### 🐛 Bug Fixes

- *(tool)* Skip unsupported managed tools during update

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.94
## [0.1.93] - 2026-06-24

### 🚀 Features

- *(tool)* Add protoc release management

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.93
## [0.1.92] - 2026-06-18

### 🐛 Bug Fixes

- *(tool)* Create update progress rows on demand

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.92
## [0.1.91] - 2026-06-18

### 🚀 Features

- *(tool)* Show per-tool update progress

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.91
## [0.1.90] - 2026-06-13

### 🐛 Bug Fixes

- *(tool)* Use managed starship path in shell init

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.90
## [0.1.89] - 2026-06-12

### 🐛 Bug Fixes

- *(tool)* Align system installs with user-scoped tools

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.89
## [0.1.88] - 2026-06-12

### 🐛 Bug Fixes

- *(ci)* Use actions cache and show failed steps

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.88
## [0.1.87] - 2026-06-11

### 🐛 Bug Fixes

- *(tool)* Use GitHub releases as the only tool source
- *(codex)* Extend compact default timeout

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.87
## [0.1.86] - 2026-06-10

### 🚀 Features

- *(tool)* Show per-tool download progress in batch updates

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.86
## [0.1.85] - 2026-06-06

### 🐛 Bug Fixes

- *(ci)* Surface colored Rust errors in logs
- *(codex)* Switch compact model to gpt-5.4-mini

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.85
## [0.1.84] - 2026-06-06

### 🐛 Bug Fixes

- *(codex)* Remove needless compact log borrows

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.84
## [0.1.83] - 2026-06-06

### 🐛 Bug Fixes

- *(codex)* Tolerate non-UTF8 rollout logs during compact

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.83
## [0.1.82] - 2026-06-03

### 🐛 Bug Fixes

- *(deps)* Read manifests without invoking cargo
- *(deps)* Shorten crates cache TTL

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.82
## [0.1.81] - 2026-05-24

### 🚀 Features

- *(deps)* Audit GitHub Action version drift

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.81
## [0.1.80] - 2026-05-24

### 🚀 Features

- *(codex)* Add app-server backed compact command

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.80
## [0.1.79] - 2026-05-20

### ⚡ Performance

- *(tool)* Parallelize batch updates and fast-path latest checks

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.79
## [0.1.78] - 2026-05-20

### 🚀 Features

- *(tool)* Improve update resolution and tool scope selection

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.78
## [0.1.77] - 2026-05-18

### 🚀 Features

- Improve dependency audits and remote IDE inspection

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.77
## [0.1.76] - 2026-05-17

### 🐛 Bug Fixes

- Ci
- *(ide)* Treat connected Zed sessions as live

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.76
## [0.1.75] - 2026-05-17

### 🚀 Features

- *(ide)* Show Zed remote sessions in ps

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.75
## [0.1.74] - 2026-05-16

### 🚀 Features

- *(deps)* Surface dependency update plans in audits

### 🐛 Bug Fixes

- *(command)* Harden state persistence and session cleanup
- Harden temp cleanup and IDE directory scans

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.74
## [0.1.73] - 2026-05-15

### 🐛 Bug Fixes

- *(codex)* Prevent stale tmux server state from exposing workspace args

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.73
## [0.1.72] - 2026-05-15

### 🚀 Features

- Add GitHub Actions failure log lookup

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.72
## [0.1.71] - 2026-05-15

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.71
## [0.1.70] - 2026-05-15

### 🐛 Bug Fixes

- *(tool)* Keep IDE terminal helper before ble.sh init
- *(tool)* Suggest closest supported tool name

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.70
## [0.1.69] - 2026-05-13

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.69
## [0.1.68] - 2026-05-12

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.68
## [0.1.67] - 2026-05-12

### 🚀 Features

- *(tool)* Add actionlint release policy
- *(ide)* Improve remote backend diagnostics
- *(tool)* Support Zed bash integrations

### 🐛 Bug Fixes

- *(tool)* Reject future-dated latest cache entries

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.67
## [0.1.66] - 2026-05-08

### 🚀 Features

- *(codex)* Trim tmux statusline labels

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.66
## [0.1.65] - 2026-05-07

### ⚙️ Miscellaneous Tasks

- *(ci)* Update
- Release za version 0.1.65
## [0.1.64] - 2026-05-07

### 🚀 Features

- *(codex)* Show Rust metadata and code stats in tmux status

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.64
## [0.1.63] - 2026-05-07

### 🚀 Features

- *(codex)* Show workspace metrics in tmux statusline

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.63
## [0.1.62] - 2026-05-05

### 🚀 Features

- *(tool)* Add Codex alpha update channel

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.62
## [0.1.61] - 2026-05-05

### 🐛 Bug Fixes

- *(cli)* Improve user-facing status messages

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.61
## [0.1.60] - 2026-04-30

### 🚀 Features

- *(pin)* Add package and action pin resolver
- *(tool)* Add sccache release policy

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.60
## [0.1.59] - 2026-04-24

### 🚀 Features

- *(ide)* Route JetBrains agent launches through za run

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.59
## [0.1.58] - 2026-04-22

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.58
## [0.1.57] - 2026-04-22

### 🐛 Bug Fixes

- *(tool)* Stabilize JetBrains bash init for starship and ble.sh

### 🚜 Refactor

- *(locking)* Replace fs4 with std file locks
- *(deps)* Replace low-level crates with std and rust alternatives

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.57
## [0.1.56] - 2026-04-21

### 🚀 Features

- *(codex)* Add workspace-scoped ps and global stop

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.56
## [0.1.55] - 2026-04-20

### 🚀 Features

- *(tool)* Add cargo-fuzz install support

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.55
## [0.1.54] - 2026-04-14

### 🚀 Features

- *(ide)* Add toolbox IPC fix command

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.54
## [0.1.53] - 2026-04-13

### 🚀 Features

- *(ai)* Add command routing and savings analytics
- *(tool)* Add btm release policy with bottom alias
- *(tool)* Add hyperfine release policy

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.53
## [0.1.52] - 2026-04-10

### 🚀 Features

- *(diff)* Add daily change stats

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.52
## [0.1.51] - 2026-04-09

### 🚀 Features

- *(cli)* Add completion, deps, tool, port, and ci diagnostics
- Add dependency, CI, port, and auth diagnostics
- *(diff)* Add change-kind summaries and kind filters

### 🚜 Refactor

- *(command)* Split ci, deps, and tool into submodules

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.51
## [0.1.50] - 2026-04-08

### 🚀 Features

- *(tool)* Add bpftop release policy

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.50
## [0.1.49] - 2026-04-03

### 🚜 Refactor

- *(completion)* Align completion integration with shellcomp 0.1.11

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.49
## [0.1.48] - 2026-04-01

### 🚀 Features

- *(tool)* Add compact bulk updates with parallel checks
- *(deps)* Add compact audit output with verbose inventory
- *(tool)* Unify batch install, update, and sync output
- *(cli)* Add shared semantic terminal colors

### 🐛 Bug Fixes

- *(tool)* Retry transient release metadata and downloads
- *(tool)* Smooth download retry and fallback output

### ⚙️ Miscellaneous Tasks

- *(test)* Run nextest with the correct cargo subcommand
- Release za version 0.1.48
## [0.1.47] - 2026-03-31

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.47
## [0.1.46] - 2026-03-31

### 🚀 Features

- *(tool)* Add cargo-nextest

### 🐛 Bug Fixes

- *(ci)* Redesign gh ci output and update hash encoding
- *(tool)* Fall back to single-stream after range download failures
- *(tool)* Reduce update output noise

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.46
## [0.1.45] - 2026-03-27

### 🚀 Features

- *(diff)* Add diff tui

### 🐛 Bug Fixes

- *(release)* Define immutable binary release contract

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.45
## [0.1.44] - 2026-03-23

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.44
## [0.1.43] - 2026-03-23

### 🚀 Features

- *(port)* Add local port listing with /proc-based ownership scan

### ⚙️ Miscellaneous Tasks

- Add .justfile
- Release za version 0.1.43
## [0.1.42] - 2026-03-17

### 🐛 Bug Fixes

- *(tool)* Align ls columns for long version strings

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.42
## [0.1.41] - 2026-03-17

### 🚀 Features

- *(tool)* Add ble.sh

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.41
## [0.1.40] - 2026-03-17

### 🚀 Features

- *(tool)* Add ble.sh

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.40
## [0.1.39] - 2026-03-17

### 🚀 Features

- *(tool)* Add starship

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.39
## [0.1.38] - 2026-03-17

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.38
## [0.1.37] - 2026-03-17

### 🚀 Features

- *(tool)* Add git-cliff
- *(tool)* Add cargo-release

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.37
## [0.1.36] - 2026-03-17

### 🚀 Features

- *(tool)* Support installing multiple tools in one command

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.36
## [0.1.35] - 2026-03-16

### 🐛 Bug Fixes

- Ci

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.35
## [0.1.34] - 2026-03-16

### 🚀 Features

- *(release)* Publish stable install aliases for GitHub binaries

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.34
## [0.1.33] - 2026-03-16

### 🚀 Features

- Add oha
- Add cross

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.33
## [0.1.32] - 2026-03-13

### 🚀 Features

- *(tool)* Refine tool management ergonomics and reliability

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.32
## [0.1.31] - 2026-03-11

### 🚜 Refactor

- Polish diff, codex top, completion, and tool output

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.31
## [0.1.30] - 2026-03-11

### 🐛 Bug Fixes

- *(completion)* Add managed activation fallback and install messaging

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.30
## [0.1.29] - 2026-03-11

### 🚀 Features

- *(completion)* Add shell completion install support

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.29
## [0.1.28] - 2026-03-10

### 🚀 Features

- *(diff)* Add github-style stat blocks
- *(diff)* Add adaptive large-change risk threshold

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.28
## [0.1.27] - 2026-03-10

### 🚀 Features

- *(tool)* Add parallel range downloads with fallback

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.27
## [0.1.26] - 2026-03-10

### 🚀 Features

- Add za diff review command
- *(codex-top)* Add stream filters and event detail drill-down

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.26
## [0.1.25] - 2026-03-10

### 🐛 Bug Fixes

- *(codex)* Restore live otel streaming in top view
- *(codex)* Preserve terminal scrollback when attaching tmux sessions

### 🚜 Refactor

- Harden codex, ci, and git edge-case handling
- *(codex)* Split modules

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.25
## [0.1.24] - 2026-03-09

### 🚀 Features

- Improve codex tmux fallback and ci watch output

### 🐛 Bug Fixes

- Treat missing tmux socket as no-server state for codex

### 🚜 Refactor

- Unify GitHub commands under za gh

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.24
## [0.1.23] - 2026-03-08

### 🚀 Features

- Add managed codex sessions and graceful tmux fallback

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.23
## [0.1.22] - 2026-03-06

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.22
## [0.1.21] - 2026-03-06

### 🐛 Bug Fixes

- Audit active Cargo dependencies from the resolved feature graph

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.21
## [0.1.20] - 2026-03-06

### 🚀 Features

- Add dependency governance signals to deps audit

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.20
## [0.1.19] - 2026-03-06

### 🐛 Bug Fixes

- Harden git auth verification
- Harden process identity, proxy wiring, and temp/cache safety

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.19
## [0.1.18] - 2026-03-05

### 🐛 Bug Fixes

- Clippy

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.18
## [0.1.17] - 2026-03-05

### 🚀 Features

- *(git)* Add GitHub credential helper auth

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.17
## [0.1.16] - 2026-03-04

### 🚀 Features

- Add ide management

### ⚡ Performance

- *(ide)* Speed up ide ps

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.16
## [0.1.15] - 2026-03-03

### 🚀 Features

- Harden tool update interruption cleanup and signal handling

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.15
## [0.1.14] - 2026-02-27

### 🚀 Features

- Add za update
- *(tool)* Add manifest-based za tool sync for batch updates
- Harden self-update and fix Docker multi-arch build

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.14
## [0.1.13] - 2026-02-27

### ⚙️ Miscellaneous Tasks

- Update ci
- Release za version 0.1.13
## [0.1.12] - 2026-02-27

### ⚙️ Miscellaneous Tasks

- Update ci
- Release za version 0.1.12
## [0.1.11] - 2026-02-27

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.11
## [0.1.10] - 2026-02-27

### 🚀 Features

- [**breaking**] Redesign CLI around

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.10
## [0.1.9] - 2025-09-17

### ⚙️ Miscellaneous Tasks

- Update Cargo.toml
- Release za version 0.1.9
## [0.1.8] - 2025-09-17

### ⚙️ Miscellaneous Tasks

- Update ci
- Release za version 0.1.8
## [0.1.7] - 2025-09-17

### ⚙️ Miscellaneous Tasks

- Update ci
- Release za version 0.1.6
- Release za version 0.1.7
## [0.1.5] - 2025-09-17

### 🚀 Features

- Add some sub command

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.4
- Release za version 0.1.5
## [0.1.3] - 2025-05-10

### ⚙️ Miscellaneous Tasks

- Release za version 0.1.3
## [0.1.2] - 2025-05-10

### 🚀 Features

- Add stats command

### ⚙️ Miscellaneous Tasks

- Add docker image
- Release za version 0.1.2
## [0.1.1] - 2025-05-07

### ⚙️ Miscellaneous Tasks

- Init commit
- *(docs)* Add CHANGELOG.md
- Release za version 0.1.1
