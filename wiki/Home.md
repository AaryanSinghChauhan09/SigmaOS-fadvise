# SigmaOS-fadvise

fadvise(1)-compatible posix_fadvise wrapper: file/fd operand modes, ul_parse_size ranges for -l/-o, strtos32 fd, errno-valued advise return, permuting getopt_long + POSIXLY_CORRECT (util-linux fadvise port)

## Overview

`SigmaOS-fadvise` — fadvise(1)-compatible posix_fadvise wrapper: file/fd operand modes, ul_parse_size ranges for -l/-o, strtos32 fd, errno-valued advise return, permuting getopt_long + POSIXLY_CORRECT (util-linux fadvise port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
