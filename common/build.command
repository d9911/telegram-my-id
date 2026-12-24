#!/bin/sh
# One start builds everything anew: the installers for macOS, Windows and Ubuntu, into dist.
# macOS: double click in Finder. Terminal: common/build.command [all|local|build|start|dev|doctor]
#   all    every system (default); Windows and Ubuntu need Docker, for example OrbStack
#   build  only this computer
#   local  only this computer, then open the installer
cd "$(dirname "$0")/.." || exit 1
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
export PATH
action=${1:-all}
mkdir -p build
log=build/last-build.log

find_python() {
    for candidate in ${PYTHON:-} python3 python3.14 python3.13 python3.12 python3.11; do
        if "$candidate" -c 'import sys, tomllib' 2>/dev/null; then
            printf '%s' "$candidate"
            return
        fi
    done
}

run() {
    python=$(find_python)
    if [ -z "$python" ]; then
        echo "Нужен Python 3.11 или новее. На Mac: brew install python"
        return 1
    fi
    if ! command -v cargo >/dev/null; then
        echo "Нужен Rust. Установка: https://rustup.rs"
        return 1
    fi
    "$python" common/project.py "$action"
}

{
    run
    echo $? > build/last-build.status
} 2>&1 | tee "$log"
status=$(cat build/last-build.status)

echo
version=$(sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -n 1)
if [ "$status" -ne 0 ]; then
    echo "НЕ ВСЁ СОБРАНО. Причина выше и в файле $log"
else
    echo "ГОТОВО, версия $version."
fi
case $action in
    all | local | build | start)
        # Only the files of this version; older ones are in dist/previous.
        found=$(find dist -maxdepth 1 -type f \( -name "*$version*" -o -name '*.zip' \) -exec ls -lh {} + 2>/dev/null)
        if [ -n "$found" ]; then
            echo "$found" | awk '{ print "  " $5, $6, $7, $8, $9 }'
            [ "$(uname)" != Darwin ] || [ "$action" = local ] || [ "$action" = start ] || open dist
        else
            echo "  В папке dist новых файлов нет."
        fi
        ;;
esac
if [ -t 0 ] && [ $# -eq 0 ]; then
    printf 'Нажмите Enter, чтобы закрыть. '
    read -r _
fi
exit "$status"
