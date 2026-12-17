.PHONY: build test demo catalog serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1099 demo
catalog: build
	./bin/ara1099 catalog
serve: build
	./bin/ara1099 serve
grafico: build
	./bin/ara1099 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1099 grafico /tmp/ara1099-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1099-grafico-check.svg
	./bin/ara1099 demo > /dev/null
	./bin/ara1099 catalog pontes > /dev/null
clean:
	cargo clean
