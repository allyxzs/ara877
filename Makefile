# ARA 877 — RPG de Mesa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara877 demo

serve: build
	./bin/ara877 serve

grafico: build
	./bin/ara877 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara877 grafico /tmp/grafico-877.svg
	diff assets/grafico.svg /tmp/grafico-877.svg
	./bin/ara877 demo > /dev/null
	./bin/ara877 campanha exemplo/campanha-demo.json > /dev/null

clean:
	cargo clean
