"""Text above the list of changes in a release: which file to take."""

import sys

version = sys.argv[1].removeprefix("v")
print(f"""| System | File |
| --- | --- |
| Windows 10 and 11, 64-bit | `TelegramMyID-{version}-windows-x86_64-setup.exe` |
| macOS, Apple silicon and Intel | `TelegramMyID-{version}-macos-universal.dmg` |
| Ubuntu 24.04, Intel or AMD | `telegram-my-id_{version}_amd64.deb` |
| Ubuntu 24.04, ARM | `telegram-my-id_{version}_arm64.deb` |

The ZIP files hold the same application without an installer. `SHA256SUMS.txt` holds the checksums.
Version 0.2.2 and newer finds the next one itself: Settings, then the updates button.

The files are not signed with a paid certificate, so Windows and macOS warn about an unknown
developer. The [README](https://github.com/d9911/telegram-my-id#install) explains the first start.
""")
