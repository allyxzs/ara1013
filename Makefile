# ARA 1013 Guardião de Oceanos
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1013 demo

grafico: build
	./bin/ara1013 grafico assets/grafico.svg

serve: build
	./bin/ara1013 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara1013 grafico /tmp/ara1013-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1013-grafico-check.svg
	./bin/ara1013 demo > /dev/null
	./bin/ara1013 risco exemplo/risco.json > /dev/null

clean:
	cargo clean
