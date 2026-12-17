.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1319 demo
serve: build
	./bin/ara1319 serve
grafico: build
	./bin/ara1319 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1319 grafico /tmp/ara1319-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1319-grafico-check.svg
	./bin/ara1319 demo > /dev/null
	./bin/ara1319 plan exemplo/fragmentos.json > /dev/null
clean:
	cargo clean
