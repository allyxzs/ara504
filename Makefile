# ARA 504 — Beleza & Estética
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara504 demo

serve: build
	./bin/ara504 serve

grafico: build
	./bin/ara504 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara504 demo > /dev/null
	./bin/ara504 agenda exemplo/agenda.json --data 2026-12-15 > /dev/null
	./bin/ara504 grafico /tmp/grafico-504.svg
	diff assets/grafico.svg /tmp/grafico-504.svg

clean:
	cargo clean
