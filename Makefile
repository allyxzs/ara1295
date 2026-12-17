.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1295 demo
serve: build
	./bin/ara1295 serve
grafico: build
	./bin/ara1295 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1295 grafico $${TMPDIR:-/tmp}/ara1295-grafico-check.svg
	diff assets/grafico.svg $${TMPDIR:-/tmp}/ara1295-grafico-check.svg
	./bin/ara1295 demo > /dev/null
	./bin/ara1295 analyze exemplo/loja.json > /dev/null
clean:
	cargo clean
