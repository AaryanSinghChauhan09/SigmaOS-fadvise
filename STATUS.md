# fadvise — Current Working & Connection Status

## Component

- **Name:** fadvise
- **Description:** util-linux `fadvise(1)` port — apply `posix_fadvise(2)` advice to a file or fd
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: faithful port of util-linux 2.41.3 `sys-utils/fadvise.c`.
- Engine (`src/lib.rs`): `posix_fadvise` libc wrapper (errno-valued
  return), `ul_parse_size` port for `-l`/`-o` (K/M/G/T/P/E/Z/Y +
  iB/B bases + fractions, errno-faithful), `ul_strtos64`+i32-range
  port for `-d` (`strtos32_or_err`), `open(O_RDONLY)`/`close`,
  `setlocale`, `strerror`.
- CLI (`src/main.rs`): full permuting `getopt_long` replica —
  short clusters with attached/separate args, unique-prefix long
  abbreviations, `--` boundary, `POSIXLY_CORRECT` stop-at-operand,
  glibc diagnostics (raw argv[0] for getopt errors, canonical long
  names for requires/doesn't-allow-arg, ambiguous `--=x` listing all
  six longopts in table order). Post-getopt check order matches C:
  `no file specified` → `specify either` → `specify one`, each
  warnx+errtryhelp rc1. `-d -1` collides with the unset sentinel.
- Verification: **114 differential invocations byte-identical**
  (stdout+stderr+rc) vs `/usr/bin/fadvise` (util-linux 2.41.3) —
  every advice value, fd modes incl. live `-d 0/1` (ESPIPE/EBADF),
  all parse-error paths, getopt diagnostics, POSIXLY_CORRECT.
- Gates: `cargo build`, `cargo test` (19 tests), `cargo clippy
  --all-targets -- -D warnings`, `cargo fmt --check` — all green.

## Contract

- Provides: `fadvise`, `sigmaos-fadvise`
- Depends on: libc only
- Interconnect hook: `tools-sigmaos.sh`
