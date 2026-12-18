.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1483 demo
grafico: build
	./bin/ara1483 grafico assets/grafico.svg
serve: build
	./bin/ara1483 serve
assets:
	python3 tools/make_assets.py
check: test build
	./bin/ara1483 grafico /tmp/ara1483-grafico.svg
	diff assets/grafico.svg /tmp/ara1483-grafico.svg
	./bin/ara1483 demo > /dev/null
	./bin/ara1483 filter exemplo/filtro.json > /dev/null
	@echo CHECK OK
clean:
	cargo clean
