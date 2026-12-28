// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for the SigmaOS-fadvise engine.

use sigmaos_fadvise as fa;

#[test]
fn advice_table_matches_upstream_order() {
    let names: Vec<&str> = fa::ADVICES.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names,
        [
            "normal",
            "sequential",
            "random",
            "noreuse",
            "willneeded",
            "dontneed"
        ]
    );
    assert_eq!(fa::ADVICES[5].1, fa::advice::DONTNEED);
}

#[test]
fn parse_i32_accepts_signed_decimal() {
    assert_eq!(fa::parse_i32("0"), Ok(0));
    assert_eq!(fa::parse_i32("-1"), Ok(-1));
    assert_eq!(fa::parse_i32("2147483647"), Ok(i32::MAX));
    assert_eq!(fa::parse_i32("-2147483648"), Ok(i32::MIN));
    assert_eq!(fa::parse_i32(" 5"), Ok(5));
    assert_eq!(fa::parse_i32("+7"), Ok(7));
}

#[test]
fn parse_i32_rejects_junk_as_einval() {
    for s in ["", "x", "5x", "0x10", "1.5", "-"] {
        assert_eq!(fa::parse_i32(s), Err(libc::EINVAL), "input {s:?}");
    }
}

#[test]
fn parse_i32_rejects_range_as_erange() {
    assert_eq!(fa::parse_i32("2147483648"), Err(libc::ERANGE));
    assert_eq!(fa::parse_i32("-2147483649"), Err(libc::ERANGE));
    assert_eq!(fa::parse_i32("99999999999999999999"), Err(libc::ERANGE));
}

#[test]
fn parse_size_accepts_suffixes() {
    assert_eq!(fa::parse_size_arg("0"), Ok(0));
    assert_eq!(fa::parse_size_arg("10"), Ok(10));
    assert_eq!(fa::parse_size_arg("1K"), Ok(1024));
    assert_eq!(fa::parse_size_arg("1KB"), Ok(1000));
    assert_eq!(fa::parse_size_arg("1KiB"), Ok(1024));
    assert_eq!(fa::parse_size_arg("0x10"), Ok(16));
    assert_eq!(fa::parse_size_arg("2G"), Ok(2 * 1024 * 1024 * 1024));
}

#[test]
fn parse_size_rejects_invalid() {
    for s in ["", "x", "-1", "-0x1", "1.5Kjunk"] {
        assert!(fa::parse_size_arg(s).is_err(), "input {s:?}");
    }
}

#[test]
fn posix_fadvise_bad_fd_returns_errno() {
    // POSIX convention: returns the errno value, not -1.
    let rc = fa::posix_fadvise(999999, 0, 0, fa::advice::NORMAL);
    assert_eq!(rc, libc::EBADF);
}
