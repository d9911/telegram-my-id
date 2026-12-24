# Architecture

The bot follows the hexagonal (ports and adapters) pattern: the rules stand in the middle, and
Telegram, files, and windows connect to them from the outside.

```text
presentation/desktop ─┐
                      ├─> application ─> domain
infrastructure ───────┘
bootstrap: builds the layers above and runs them
```

## Repository

| Folder | Contents |
| --- | --- |
| `rust/` | The whole Rust project: manifest, sources, fonts, icons, and installer settings |
| `common/` | Scripts behind every `make` command |
| `site/`, `index.html` | Preview page for GitHub Pages |
| `docs/` | Documentation, translations of the README, screenshots, and `archive/` |
| `.github/` | Checks, releases with installers, publication of the page, and the yearly update of the years |

## Layers in `rust/src`

| Folder | Responsibility | Key files |
| --- | --- | --- |
| `domain/` | Commands, choice of language, random values, text of the profile, and the `LanguageRepository` port | `entities/command.rs`, `services/`, `repositories/language_repository.rs` |
| `application/` | One use case per command and the handlers of Telegram updates | `use_cases/`, `handlers/` |
| `infrastructure/` | Adapters: language file, keyboards, `.env` and paths, updates from GitHub Releases, installation lock | `persistence/`, `telegram/`, `settings.rs`, `update.rs`, `installer_lock.rs` |
| `presentation/` | Desktop window: state, drawing, design tokens, and the local preview | `desktop/mod.rs`, `desktop/views.rs`, `desktop/sketch.rs`, `desktop/appearance.rs`, `desktop/preview.rs` |
| `bootstrap/` | Wiring of the layers, long polling, and the background process | `runtime.rs`, `background.rs` |
| `locales/` | Bot texts in six languages; the list is in `LANGUAGES` | `mod.rs`, `ru.rs`, `en.rs`, `es.rs`, `ko.rs`, `ja.rs`, `zh.rs` |
| `shared/` | Common types | `types.rs` |
| `main.rs`, `bin/telegram-bot.rs` | Entry points: window and command line | |

`db/data/` is not code. It keeps `languages.json` of the command-line bot; Git ignores that file.

## Known shortcuts

The pattern is not strict everywhere:

- `domain` uses the `User` and `UserId` types of teloxide instead of its own.
- The use cases take `FileLanguageRepository` directly, not the `LanguageRepository` port.
- The handlers in `application` send messages through teloxide.

## One command, step by step

1. `bootstrap/runtime.rs` receives an update and recognises `/info_user`.
2. `application/handlers/command_handler.rs` finds the language of the user through `LanguageUseCase`.
3. `InfoUserUseCase` asks `domain/services/user_service.rs` for the text.
4. The handler sends the text to Telegram.

## Preview page

`site/` repeats the same division on a small scale: `features/chat/domain` holds the rules of the bot
without browser APIs, `features/chat/ui` draws the chat, and `app/main.js` connects the features.

The page does not copy the texts by hand. `make site-texts` exports them from `rust/src/locales`, and
`make site-check` fails when they differ. The rules in `bot.js` repeat the Rust handlers, so a change
of a handler needs the same change there.

## Look of the window

`appearance.rs` holds the colours, fonts, and sizes. `sketch.rs` draws every outline, hatched shadow,
button, and illustration in code; nothing is a picture. The shape of a line comes from a fixed seed,
so the window stays still, and only the badge is redrawn while the bot works. `views.rs` arranges
these parts on the three tabs.

Titles and buttons use Shantell Sans, long texts use Inter. `common/subset-fonts.py` makes the small
copies of Shantell Sans and Noto Sans SC from the full files.

## Add a language

1. Copy `locales/en.rs`, translate it, and add it to `LANGUAGES` and `get_locale` in `locales/mod.rs`.
2. Check that the fonts of the window have its letters.
3. Run `make site-texts` and `make check`.

## Add a command

1. Add it to `domain/entities/command.rs`.
2. Add its texts to all files in `locales/` and a line to `use_cases/help_use_case.rs`.
3. Write the use case and call it from `command_handler.rs`.
4. Add it to `desktop/preview.rs` and to `site/features/chat/domain/bot.js`.
5. Run `make check`, `make site-texts`, and `make site-check`.
