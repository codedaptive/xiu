#!/bin/sh
if [ "${TINGCLEAN_ALLOW_UNINIT:-0}" != 1 ]; then
  echo "tingclean: withheld: ccting uninit may remove unrelated files and is not yet proven safe (creator #8457); nothing removed; set TINGCLEAN_ALLOW_UNINIT=1 to run it anyway"
  exit 3
fi
target="${1:-.}"
root=$(cd "$target" 2>/dev/null && pwd -P) || { echo "tingclean: no folder at $target; nothing removed, 0 bytes"; exit 0; }
dir="$root/.ccting"
home=$(cd "$HOME" 2>/dev/null && pwd -P)
case "$root" in
  /|"$home") echo "tingclean: refused at $root: a filesystem root or the home folder; nothing removed"; exit 2 ;;
esac
if [ -L "$dir" ]; then
  echo "tingclean: refused: $dir is a link; nothing removed"; exit 2
fi
if [ ! -d "$dir" ]; then
  echo "tingclean: no Ting index in $root; nothing removed, 0 bytes"; exit 0
fi
if [ "${TINGCLEAN_SHARED:-0}" != 1 ]; then
  git_dir=$(git -C "$root" rev-parse --path-format=absolute --git-dir 2>/dev/null)
  common_dir=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
  if [ -n "$git_dir" ] && [ "$git_dir" = "$common_dir" ]; then
    echo "tingclean: refused at $root: the repository's main checkout, which other checkouts share; set TINGCLEAN_SHARED=1 to clean it; nothing removed"
    exit 2
  fi
fi
extra=$(find "$dir" -mindepth 1 \( -type d -o -type l -o \( -type f ! -name 'ccting*' ! -name writer.pid ! -name .gitignore ! -name '*.lock' \) \) -print)
if [ -n "$extra" ]; then
  echo "tingclean: refused: $dir holds files that are not Ting's disposable index; nothing removed:"
  echo "$extra"
  exit 2
fi
if ! command -v ccting >/dev/null 2>&1; then
  echo "tingclean: ccting is not on PATH, so its handles cannot be closed; index left at $dir"; exit 1
fi
bytes=0
for f in "$dir"/* "$dir"/.[!.]*; do
  [ -f "$f" ] && bytes=$((bytes + $(wc -c < "$f")))
done
if ! ccting uninit -f "$root" > /dev/null; then
  echo "tingclean: ccting uninit failed at $root; index left at $dir"; exit 1
fi
if [ -e "$dir" ]; then
  echo "tingclean: $dir is still present after ccting uninit"; exit 1
fi
echo "tingclean: removed the Ting index at $dir, $bytes bytes"
