# co2-aware

Telegram bot (Rust) for one group/channel. Modules plug into the bot core; the first one is
`air`: it reads PM2.5, PM10, CO2 and temperature from Home Assistant, posts traffic-light notifications and answers `/now`.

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
- `src/air/` — air module: config/levels/hysteresis, messages, notification state machine.
- `src/homeassistant.rs` — `Source` over the HA REST API (`/api/states/<entity>`).
- `src/telegram.rs` — minimal Bot API client (long polling, sendMessage); strips the token from errors.
- `src/main.rs` — wiring; reads `CONFIG_PATH` (config.yaml) and `SECRETS_PATH` (secrets.yaml).

## Commands

No local Rust toolchain is required: the Makefile falls back to the `rust:1-slim` container.

- `make test` — unit + acceptance
- `make accept` — acceptance specs only
- `make lint` — fmt + clippy
- `make up` / `make logs` — docker compose
