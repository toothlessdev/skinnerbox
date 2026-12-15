#!/usr/bin/env bash
# PostToolUse hook: formats and lints the Rust file Claude just edited.
# Exit 2 sends the problems back to Claude so it fixes them in the same turn.
set -uo pipefail

project_dir="${CLAUDE_PROJECT_DIR:-$PWD}"
file_path="$(jq -r '.tool_input.file_path // empty')"

[[ -n "$file_path" && -f "$file_path" ]] || exit 0
case "$file_path" in
  "$project_dir"/target/*) exit 0 ;;
  "$project_dir"/*.rs) ;;
  "$project_dir"/lint/*.yml)
    output="$(cd "$project_dir" && ast-grep test --skip-snapshot-tests 2>&1)" || {
      printf 'ast-grep test failed:\n%s\n' "$output" >&2
      exit 2
    }
    exit 0
    ;;
  *) exit 0 ;;
esac

find_package_name() {
  local dir
  dir="$(dirname "$1")"
  while [[ "$dir" == "$project_dir"* ]]; do
    if grep -q '^\[package\]' "$dir/Cargo.toml" 2>/dev/null; then
      sed -n 's/^name = "\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1
      return
    fi
    dir="$(dirname "$dir")"
  done
}

problems=""
relative_path="${file_path#"$project_dir"/}"

rustfmt --edition 2024 "$file_path" 2>/dev/null || problems+="rustfmt could not parse $relative_path"$'\n'

scan_output="$(cd "$project_dir" && ast-grep scan --error "$relative_path" 2>&1)" ||
  problems+="ast-grep:"$'\n'"$scan_output"$'\n'

package_name="$(find_package_name "$file_path")"
if [[ -n "$package_name" ]]; then
  clippy_output="$(cd "$project_dir" &&
    cargo clippy --quiet --package "$package_name" --all-targets --message-format short -- -D warnings 2>&1)" ||
    problems+="cargo clippy -p $package_name:"$'\n'"$clippy_output"$'\n'
fi

[[ -z "$problems" ]] && exit 0
printf '%s\n%s' "$relative_path" "$problems" >&2
exit 2
