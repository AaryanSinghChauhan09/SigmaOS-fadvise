// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI tests for sigmaos-fadvise.

use std::process::Command;

fn fadvise(args: &[&str]) -> (i32, Vec<u8>, Vec<u8>) {
    let out = Command::new(env!("CARGO_BIN_EXE_sigmaos-fadvise"))
        .args(args)
        .output()
        .expect("spawn fadvise");
    (out.status.code().unwrap_or(-1), out.stdout, out.stderr)
}

#[test]
fn no_args_is_no_file() {
    let (rc, _, err) = fadvise(&[]);
    assert_eq!(rc, 1);
    let m = String::from_utf8_lossy(&err);
    assert!(m.contains("no file specified"), "{m}");
    assert!(m.contains("Try '"), "{m}");
}

#[test]
fn file_and_fd_is_either_error() {
    let (rc, _, err) = fadvise(&["-d", "0", "/dev/null"]);
    assert_eq!(rc, 1);
    assert!(String::from_utf8_lossy(&err).contains("specify either file descriptor or file name"));
}

#[test]
fn two_files_is_one_error() {
    let (rc, _, err) = fadvise(&["/dev/null", "/dev/null"]);
    assert_eq!(rc, 1);
    assert!(String::from_utf8_lossy(&err).contains("specify one file descriptor or file name"));
}

#[test]
fn bad_fd_reports_errno_value() {
    let (rc, _, err) = fadvise(&["-d", "999"]);
    assert_eq!(rc, 1);
    assert!(String::from_utf8_lossy(&err).contains("failed to advise: Bad file descriptor"));
}

#[test]
fn missing_file_is_cannot_open() {
    let (rc, _, err) = fadvise(&["/nonexistent-xyz"]);
    assert_eq!(rc, 1);
    let m = String::from_utf8_lossy(&err);
    assert!(
        m.contains("cannot open /nonexistent-xyz: No such file or directory"),
        "{m}"
    );
}

#[test]
fn invalid_advice_is_errx() {
    let (rc, _, err) = fadvise(&["-a", "bogus", "/dev/null"]);
    assert_eq!(rc, 1);
    let m = String::from_utf8_lossy(&err);
    assert!(m.contains("invalid advice argument: 'bogus'"), "{m}");
    assert!(!m.contains("Invalid argument"), "{m}");
}

#[test]
fn invalid_length_is_err_with_suffix() {
    let (rc, _, err) = fadvise(&["-l", "xyz", "/dev/null"]);
    assert_eq!(rc, 1);
    let m = String::from_utf8_lossy(&err);
    assert!(
        m.contains("invalid length argument: 'xyz': Invalid argument"),
        "{m}"
    );
}

#[test]
fn invalid_fd_junk_is_errx() {
    let (rc, _, err) = fadvise(&["-d", "0x10", "/dev/null"]);
    assert_eq!(rc, 1);
    let m = String::from_utf8_lossy(&err);
    assert!(m.contains("invalid fd argument: '0x10'"), "{m}");
    assert!(!m.contains("range"), "{m}");
}

#[test]
fn fd_minus_one_is_unset() {
    let (rc, _, err) = fadvise(&["-d", "-1"]);
    assert_eq!(rc, 1);
    assert!(String::from_utf8_lossy(&err).contains("no file specified"));
}

#[test]
fn success_on_dev_null() {
    for args in [
        vec!["/dev/null"],
        vec!["-a", "sequential", "/dev/null"],
        vec!["-l", "4K", "-o", "1M", "/dev/null"],
        vec!["-d", "0"],
    ] {
        let (rc, _, err) = fadvise(&args);
        assert_eq!(rc, 0, "args {args:?} stderr {err:?}");
    }
}

#[test]
fn permuted_options_after_operand() {
    // getopt permutes: options after the file still apply.
    let (rc, _, _) = fadvise(&["/dev/null", "-a", "normal"]);
    assert_eq!(rc, 0);
}

#[test]
fn help_and_version() {
    let (rc, out, _) = fadvise(&["--help"]);
    assert_eq!(rc, 0);
    assert!(String::from_utf8_lossy(&out).contains("Available values for advice:"));
    let (rc, out, _) = fadvise(&["-V"]);
    assert_eq!(rc, 0);
    assert!(String::from_utf8_lossy(&out).contains("util-linux 2.41.3"));
}
