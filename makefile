# All commands live in common/. Run `make help` for the list.
.DEFAULT_GOAL := dev
CARGO ?= cargo
NODE ?= node
export CARGO
ifeq ($(OS),Windows_NT)
PYTHON ?= python
else
PYTHON ?= python3
endif
APP_ACTIONS := help doctor setup dev cli all build local run start check test lint fmt fmt-check
.PHONY: $(APP_ACTIONS) icons version site site-texts site-check

$(APP_ACTIONS):
	"$(PYTHON)" common/project.py $@

version:
	"$(PYTHON)" common/set-version.py $(NEW)

icons:
	$(NODE) common/generate-icons.mjs

# Preview page
site:
	"$(PYTHON)" -m http.server 8000 --bind 127.0.0.1
site-texts:
	$(NODE) common/export-locales.mjs
site-check:
	$(NODE) .github/scripts/check-site.mjs
	$(NODE) common/export-locales.mjs --check
	$(NODE) --test site/features/chat/domain/bot.test.js
