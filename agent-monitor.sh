#!/bin/sh
# Install a fixed read-only counter, not a cron command that executes repository code.
set -eu
cd "$(dirname "$0")"
dir="$PWD/.agent-monitor"
case "$dir" in
    *"'"*|*'%'*|*'
'*) echo 'Unsupported cron path' >&2; exit 1 ;;
esac
umask 077
mkdir -p "$dir"
tag="# seoul-agent-monitor $dir"
counter='[ -f running ] || exit 0; now=$(date +%s); mtime=$(stat -f %m running) || exit 1; '
counter=$counter'awk -v now="$now" -v mtime="$mtime" '"'"'NF == 1 && !seen[$1]++ { n++ }
END {if (now-mtime > 120) print now, "STALE"; else print now, (n < 20 ? "LOW" : "OK"), n+0, "/ 20"}'"'"' running'
case "${1:-}" in
    check)
        cd "$dir"
        sh -c "$counter"
        ;;
    install|remove)
        tmp=$(mktemp -d "$dir/tmp.XXXXXX")
        trap 'rm -f "$tmp/old" "$tmp/new" "$tmp/error"; rmdir "$tmp"' EXIT
        if ! LC_ALL=C crontab -l >"$tmp/old" 2>"$tmp/error"; then
            grep -q 'no crontab for' "$tmp/error" || { cat "$tmp/error" >&2; exit 1; }
        fi
        awk -v tag="$tag" 'substr($0, length($0)-length(tag)+1) != tag' "$tmp/old" >"$tmp/new"
        if [ "$1" = install ]; then
            # cron treats unescaped percent signs as stdin delimiters.
            cmd=$(printf '%s' "$counter" | tr '\n' ' ' | sed 's/%/\\%/g')
            printf "* * * * * cd '%s' && test -f running || exit 0; ( %s ) >status.tmp && mv status.tmp status %s\n" "$dir" "$cmd" "$tag" >>"$tmp/new"
        fi
        cmp -s "$tmp/old" "$tmp/new" || crontab - <"$tmp/new"
        if ! crontab -l | cmp -s - "$tmp/new"; then
            echo 'Could not verify the updated user crontab. Check crontab -l in Terminal.' >&2
            exit 1
        fi
        ;;
    *) echo 'Usage: sh agent-monitor.sh install|check|remove' >&2; exit 2 ;;
esac
