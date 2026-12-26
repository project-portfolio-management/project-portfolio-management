##
# Makefile for project-portfolio-management.
##

SERVICE := project-portfolio-management-service-with-rust
UI := project-portfolio-management-ui-with-svelte

##
# make: Build everything,
##
.PHONY: default
default:
	cd $(SERVICE) && $(MAKE)
	cd $(UI) && $(MAKE) demo

##
# make help: Display this help message.
##
.PHONY: help
help:
	@awk '/^##/{a=1-a}a' $(MAKEFILE_LIST) | cut -c3-

# newline: This is a print helper when you want to embed a newline in a message.
define newline


endef

##
# make check: Check this project, such as printing some of its important tools, their versions, and paths. This task is intended to help with installation, debugging, and maintenance.
##
.PHONY: check
check::
	@echo "Check this project, such as printing some of its important tools, their versions, and paths. This task is intended to help with installation, debugging, and maintenance."

check:: check-uname check-cargo check-pnpm

##
# make check-uname: Print the uname information of the system.
##
.PHONY: check-uname
check-uname:
	@echo "\n### uname ###"
	uname -a

##
# make check-cargo: Print the version and path of the command `cargo`.
##
.PHONY: check-cargo
check-cargo:
	@echo "\n### cargo ###"
	cargo --version || true
	which -a cargo || true

##
# make check-pnpm: Print the version and path of the command `pnpm`.
##
.PHONY: check-pnpm
check-pnpm:
	@echo "\n### pnpm ###"
	pnpm --version || true
	which -a pnpm || true

##
# make lint: Proofread everything.
##
.PHONY: lint
lint: lint-markdown lint-packages

##
# make lint-markdown: Proofread Markdown files.
##
.PHONY: lint-markdown
lint-markdown:
	@bash scripts/lint-markdown.sh check --quiet

##
# make lint-packages: Check that the UI and the site use the same versions of shared packages (syncpack).
##
.PHONY: lint-packages
lint-packages:
	pnpm install --frozen-lockfile
	pnpm exec syncpack lint

##
# make publish-github-pages: Publish the website subproject to its own sibling repository.
##
.PHONY: publish-github-pages
publish-github-pages:
	bin/publish-github-pages

##
# make run-demo: Start the demo.
##
.PHONY: run-demo
run-demo: run-demo-service run-demo-ui

##
# make run-demo-service: Start the demo back-end service.
##
.PHONY: run-demo-service
run-demo-service:
	cd $(SERVICE) && $(MAKE) demo

##
# make run-demo-ui: Start the demo front-end UI.
##
.PHONY: run-demo-ui
run-demo-ui:
	cd $(UI) && $(MAKE) demo

##
# make smoke: Run the local smoke gate across all targets (scripts/ci-local.sh --smoke).
##
.PHONY: smoke
smoke:
	sh scripts/ci-local.sh --smoke

##
# make test-changed: Run the local smoke gate on targets affected by current changes (scripts/ci-local.sh --changed).
##
.PHONY: test-changed
test-changed:
	sh scripts/ci-local.sh --changed

##
# make test: Test everything.
##
.PHONY: test
test: test-service test-ui test-github-discussions test-demo test-release-gate

##
# make test-release-gate: Test the check that a release publishes only a commit whose CI run passed (PR-1).
##
.PHONY: test-release-gate
test-release-gate:
	python3 scripts/test-check-release-ci.py

##
# make test-service: Test the back-end service.
##
.PHONY: test-service
test-service:
	cd $(SERVICE) && $(MAKE) test

##
# make test-ui: Test the front-end UI.
##
.PHONY: test-ui
test-ui:
	cd $(UI) && $(MAKE) test

##
# make test-demo: Test the demo.
##
.PHONY: test-demo
test-demo:
	./bin/test-demo

##
# make test-github-discussions: Test GitHub Discussions.
##
.PHONY: test-github-discussions
test-github-discussions:
	./bin/test-github-discussions

##
# make test-benchmarks: Run the Criterion benchmarks (quick mode) of every Rust workspace.
##
.PHONY: test-benchmarks
test-benchmarks:
	./bin/test-benchmarks

##
# make test-coverage: Measure test coverage of the service workspace (cargo-llvm-cov; with DB_URL set, the database suites too).
##
.PHONY: test-coverage
test-coverage:
	./bin/test-coverage

##
# make container-check: Run containerization policy and release-verification checks.
##
.PHONY: container-check
container-check:
	python3 scripts/check-containerization.py --self-test
	python3 scripts/check-containerization.py
	python3 scripts/scan-vulnerabilities.py --self-test
	python3 scripts/update-image-digests.py --self-test
	bash scripts/test-container-release-verify.sh
	bash scripts/test-container-independence.sh --self-test

##
# make container-build: Build all OCI container images with rootless Podman.
##
.PHONY: container-build
container-build:
	scripts/container-build.sh --target all

##
# make container-smoke: Run the hardened rootless Podman smoke test suite.
##
.PHONY: container-smoke
container-smoke:
	scripts/container-smoke.sh full

##
# make ci-minimum-supported-rust-version: Check and test on the minimum supported Rust version (N-2) and the next (N-1).
##
.PHONY: ci-minimum-supported-rust-version
ci-minimum-supported-rust-version:
	./bin/make-ci-minimum-supported-rust-version
