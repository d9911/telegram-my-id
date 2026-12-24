#!/bin/sh
# Only the installer for this Mac. Every system at once: common/build.command
exec "$(dirname "$0")/build.command" build
