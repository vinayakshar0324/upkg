#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
force_flag=""

if [[ "${1:-}" == "--force" ]]; then
  force_flag="--force"
fi

if ! command -v cargo >/dev/null 2>&1; then
  printf 'error: cargo was not found in PATH\n' >&2
  printf 'install Rust first: https://rustup.rs\n' >&2
  exit 1
fi

if [[ ! -f "${repo_root}/Cargo.toml" ]]; then
  printf 'error: Cargo.toml not found next to install.sh\n' >&2
  exit 1
fi

printf 'Installing upkg with cargo...\n'
cargo install --locked --path "${repo_root}" ${force_flag}

cargo_bin="${HOME}/.cargo/bin"
path_line='export PATH="$HOME/.cargo/bin:$PATH"'

pick_rc_file() {
  case "$(basename "${SHELL:-}")" in
    bash) printf '%s/.bashrc' "${HOME}" ;;
    zsh) printf '%s/.zshrc' "${HOME}" ;;
    fish) printf '%s/.config/fish/config.fish' "${HOME}" ;;
    *) printf '%s/.profile' "${HOME}" ;;
  esac
}

ensure_path() {
  if [[ ":${PATH}:" == *":${cargo_bin}:"* ]]; then
    return
  fi

  rc_file="$(pick_rc_file)"
  mkdir -p "$(dirname "${rc_file}")"
  touch "${rc_file}"

  if [[ "${rc_file}" == *.fish ]]; then
    fish_line='fish_add_path $HOME/.cargo/bin'
    if ! grep -Fqx "${fish_line}" "${rc_file}"; then
      printf '\n%s\n' "${fish_line}" >> "${rc_file}"
      printf 'Added %s to %s\n' "${cargo_bin}" "${rc_file}"
    fi
  else
    if ! grep -Fqx "${path_line}" "${rc_file}"; then
      printf '\n%s\n' "${path_line}" >> "${rc_file}"
      printf 'Added %s to %s\n' "${cargo_bin}" "${rc_file}"
    fi
  fi
}

ensure_path

printf '\nupkg installed.\n'
printf 'Current binary: %s\n' "${cargo_bin}/upkg"
printf 'If this shell does not see it yet, run:\n'

case "$(basename "${SHELL:-}")" in
  fish) printf '  source %s/.config/fish/config.fish\n' "${HOME}" ;;
  bash) printf '  source %s/.bashrc\n' "${HOME}" ;;
  zsh) printf '  source %s/.zshrc\n' "${HOME}" ;;
  *) printf '  source %s/.profile\n' "${HOME}" ;;
esac

printf '\nThen use:\n'
printf '  upkg detect\n'
printf '  upkg list\n'
printf '  upkg tui\n'
