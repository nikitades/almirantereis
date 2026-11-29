# Uses local cargo if installed, otherwise runs it in the rust container.
DOCKER_RUN = docker run --rm -v "$(CURDIR)":/src -v co2-aware-cargo:/usr/local/cargo/registry -v co2-aware-target:/src/target -w /src rust:1-slim
LOCAL_CARGO := $(shell command -v cargo 2>/dev/null)

ifdef LOCAL_CARGO
RUN = sh -c
else
RUN = $(DOCKER_RUN) sh -c
endif

.PHONY: test unit accept lint fmt check up logs

test:
	$(RUN) 'cargo test'

unit:
	$(RUN) 'cargo test --lib'

accept:
	$(RUN) 'cargo test --test acceptance'

lint:
	$(RUN) 'rustup component add rustfmt clippy >/dev/null 2>&1; cargo fmt --check && cargo clippy --all-targets -- -D warnings'

fmt:
	$(RUN) 'rustup component add rustfmt >/dev/null 2>&1; cargo fmt'

# Reads the real sensor through Home Assistant and prints the /now message (no Telegram).
check:
	$(RUN) 'cargo run -q -- check'

up:
	docker compose up -d --build

logs:
	docker compose logs -f
