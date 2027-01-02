# SigmaOS-fadvise

fadvise(1)-compatible posix_fadvise wrapper: file/fd operand modes, ul_parse_size ranges, strtos32 fd, errno-valued advise return (util-linux fadvise port)

**Status:** Implemented · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `fadvise`, `sigmaos-fadvise`
- **Depends on:** none declared
- **Test evidence:** `cargo test (19 tests); 114 differential invocations byte-identical vs util-linux fadvise 2.41.3`
- **Next milestone:** Hardware and runtime integration

## Overview

util-linux `fadvise(1)` port — advise the kernel about file access
patterns via `posix_fadvise(2)`.

- **Category:** system
- **Engine:** rust
- **Tier:** 2
- **Language:** Rust
- **Provides:** `fadvise`, `sigmaos-fadvise`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Build & Test

```sh
cargo build
cargo test
```

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-fadvise)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
