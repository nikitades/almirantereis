# co2-aware

Telegram bot (Rust) for one group/channel. Modules plug into the bot core; the first one is
`air`: it reads PM2.5, PM10, CO2 and humidity from Home Assistant, posts traffic-light notifications,
stores every poll in SQLite and answers `/now` with the measurements captioning a 24h PNG chart
(cyberpunk, a night-vision Malinois whose mood follows the air: calm / alert / panic, 50 templates
each, random order within a mood, all shown before any repeats);
notifications come with the same chart. A level change counts only after holding `confirm_after` (5m);
improvements are reported on all-green or a two-level drop since the last notification.

## Spec-driven workflow

- `specs/*.feature` is the source of truth; the human owns it, Claude owns everything else.
- Every scenario has a unique ID tag (`@NOTIF-001`) and describes only observable behaviour:
  inputs via fake sensor / fake clock / chat messages, outputs via what the bot posted (or didn't).
- No implementation details in specs (no struct names, no internals).
- `@wip` scenarios are drafts and are skipped.
- Change flow: edit spec -> `make accept` fails -> implement -> `make accept` passes.
  Never edit a spec to make a test pass without asking.
- Step vocabulary lives in `tests/acceptance.rs`: `Given` steps are setup (their messages are discarded),
  `When` steps are the action, `Then` checks only what the latest `When` produced.
- Acceptance tests load `config.yaml.default`, so the default thresholds are part of the spec.

## Layout

- `src/bot.rs` — core: `Module` trait, command routing, chat filter, `Poster`.
- `src/air/` — air module: config/levels/hysteresis, messages, notification state machine,
  `history.rs` (SQLite), `journal.rs` (diagnostic log of every poll/level change/notification,
  `<UTC> <EVENT> <JSON>` lines in size-rotated `data/logs/air.log*`), `chart/` (SVG composed by hand, rasterised with resvg; zones come from config
  thresholds; `mood.rs` picks calm/alert/panic from the levels; `theme.rs` lists palettes and the 3×50 templates
  = palette + `scene.rs` + parametric dog `dog/` (pose, mood face, eyewear, hat, neckwear) + `props.rs`
  prop and effect + `meme.rs` overlay; fonts in `assets/fonts`).
- `src/homeassistant.rs` — `Source` over the HA REST API (`/api/states/<entity>`).
- `src/telegram.rs` — minimal Bot API client (long polling, sendMessage, sendPhoto); strips the token from errors.
- `src/main.rs` — wiring; reads `CONFIG_PATH` (config.yaml) and `SECRETS_PATH` (secrets.yaml).

## Commands

No local Rust toolchain is required: the Makefile falls back to the `rust:1-slim` container.

- `make test` — unit + acceptance
- `make accept` — acceptance specs only
- `make lint` — fmt + clippy
- `SAMPLE_DIR=/src/data/styles cargo test --lib renders_png` — render every chart style to look at
- `make up` / `make logs` — docker compose

## Delivery

- `.github/workflows/docker.yml` — fmt/clippy/tests, then a multi-arch (amd64 + arm64, native runners) image
  pushed to Docker Hub as `nikitades/almirantereis` (`latest` on main, short sha, semver tags).
  Needs repo secrets `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN`.
- `ansible/roles/almirantereis` — reusable role that deploys the image with docker compose;
  `ansible/playbook.yml` runs it standalone.
