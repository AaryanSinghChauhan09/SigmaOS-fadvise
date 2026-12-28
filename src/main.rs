// SPDX-License-Identifier: GPL-3.0-or-later
//! fadvise — apply `posix_fadvise(2)` advice to a file or descriptor.
//! Port of util-linux `sys-utils/fadvise.c` (v2.41.3).

#![forbid(unsafe_code)]

use sigmaos_fadvise as fa;
use std::env;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("fadvise")
}
fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("fadvise")
}

const USAGE: &str = "\
\nUsage:
 fadvise [options] file
 fadvise [options] --fd|-d file-descriptor

Options:
 -a, --advice <advice> applying advice to the file (default: \"dontneed\")
 -l, --length <num>    length for range operations, in bytes
 -o, --offset <num>    offset for range operations, in bytes

 -h, --help            display this help
 -V, --version         display version

Available values for advice:
  normal
  sequential
  random
  noreuse
  willneeded
  dontneed

For more details see fadvise(1).
";

const VERSION: &str = "fadvise from util-linux 2.41.3\n";

fn usage() -> ! {
    print!("{USAGE}");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    exit(0);
}

fn version() -> ! {
    print!("{VERSION}");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    exit(0);
}

/// `warnx`: `<prog>: <msg>` (no errno), then continue.
fn warnx(msg: &str) {
    eprintln!("{}: {}", prog(), msg);
}

/// `errtryhelp`: `<argv0>: <msg>` then Try-line, exit 1.
/// Used both for getopt diagnostics (argv0 prefix) and warnx+tryhelp
/// pairs where the warnx line already printed with prog prefix.
fn tryhelp_line() -> ! {
    eprintln!("Try '{} --help' for more information.", prog());
    exit(1);
}

/// getopt diagnostic + errtryhelp (first line uses raw argv[0]).
fn gopt_err(msg: &str) -> ! {
    eprintln!("{}: {}", argv0_raw(), msg);
    tryhelp_line();
}

/// `errx`: `<prog>: <msg>` no suffix, exit 1.
fn errx(msg: &str) -> ! {
    eprintln!("{}: {}", prog(), msg);
    exit(1);
}

/// `err`: `<prog>: <msg>: <strerror>` exit 1.
fn err_errno(msg: &str, errno: i32) -> ! {
    eprintln!("{}: {}: {}", prog(), msg, fa::errno_str(errno));
    exit(1);
}

/// warnx + errtryhelp pair (operand validation failures).
fn warnx_tryhelp(msg: &str) -> ! {
    warnx(msg);
    tryhelp_line();
}

/// `strtos32_or_err(optarg, "invalid fd argument")`.
fn parse_fd(arg: &[u8]) -> i32 {
    let s = String::from_utf8_lossy(arg);
    match fa::parse_i32(&s) {
        Ok(v) => v,
        Err(e) if e == libc::EINVAL => errx(&format!("invalid fd argument: '{s}'")),
        Err(e) => err_errno(&format!("invalid fd argument: '{s}'"), e),
    }
}

/// `strtosize_or_err(optarg, "invalid length|offset argument")`.
fn parse_size(arg: &[u8], which: &str) -> i64 {
    let s = String::from_utf8_lossy(arg);
    match fa::parse_size_arg(&s) {
        Ok(v) => v,
        Err(e) => err_errno(&format!("invalid {which} argument: '{s}'"), e),
    }
}

/// Long option table in declaration order: name → short char.
const LONGOPTS: &[(&str, u8, bool)] = &[
    ("advice", b'a', true),
    ("fd", b'd', true),
    ("length", b'l', true),
    ("offset", b'o', true),
    ("version", b'V', false),
    ("help", b'h', false),
];

struct Opts {
    advice: i32,
    fd: i32,
    offset: i64,
    len: i64,
    operands: Vec<Vec<u8>>,
}

/// getopt_long("a:d:hl:o:V") emulation.
///
/// Permuting mode (default): every option element is visited in argv
/// order while non-options are collected as operands (relative order
/// preserved).  `POSIXLY_CORRECT` stops scanning at the first
/// non-option.  `--` ends option processing.
fn getopt(args: &[Vec<u8>]) -> Opts {
    let mut o = Opts {
        advice: fa::advice::DONTNEED,
        fd: -1,
        offset: 0,
        len: 0,
        operands: Vec::new(),
    };
    let posix = env::var_os("POSIXLY_CORRECT").is_some();
    let mut i = 0usize;
    let mut boundary = false;
    while i < args.len() {
        let a = &args[i];
        if boundary {
            o.operands.push(a.clone());
            i += 1;
            continue;
        }
        let b = a.as_slice();
        if b == b"--" {
            boundary = true;
            i += 1;
            continue;
        }
        if b.len() <= 1 || b[0] != b'-' {
            if posix {
                // POSIX mode: first non-option ends option processing;
                // it and everything after are operands.
                o.operands.extend_from_slice(&args[i..]);
                break;
            }
            o.operands.push(a.clone());
            i += 1;
            continue;
        }
        // option element
        if b[1] == b'-' {
            // long option
            let body = &b[2..];
            let eq = body.iter().position(|&c| c == b'=');
            let (name, attached) = match eq {
                Some(p) => (&body[..p], Some(&body[p + 1..])),
                None => (body, None),
            };
            // unique-prefix match; exact match wins; empty name matches
            // all → ambiguous.
            let mut cands: Vec<&'static str> = Vec::new();
            for (lname, _, _) in LONGOPTS {
                if lname.as_bytes().starts_with(name) {
                    cands.push(*lname);
                }
            }
            let elem_str = String::from_utf8_lossy(b);
            let chosen = if cands.len() == 1 {
                cands[0]
            } else if cands.iter().any(|l| l.as_bytes() == name) {
                *cands.iter().find(|l| l.as_bytes() == name).unwrap()
            } else if cands.is_empty() {
                gopt_err(&format!("unrecognized option '{elem_str}'"));
            } else {
                let list: String = cands.iter().map(|c| format!(" '--{c}'")).collect();
                gopt_err(&format!(
                    "option '{elem_str}' is ambiguous; possibilities:{list}"
                ));
            };
            let (_, ch, req) = *LONGOPTS.iter().find(|(l, _, _)| *l == chosen).unwrap();
            let arg: Option<Vec<u8>> = if let Some(v) = attached {
                Some(v.to_vec())
            } else if req {
                i += 1;
                if i >= args.len() {
                    gopt_err(&format!("option '--{chosen}' requires an argument"));
                }
                Some(args[i].clone())
            } else {
                None
            };
            if !req && attached.is_some() {
                gopt_err(&format!("option '--{chosen}' doesn't allow an argument"));
            }
            match ch {
                b'a' => {
                    let s = String::from_utf8_lossy(arg.as_deref().unwrap());
                    match fa::ADVICES.iter().find(|(n, _)| *n == s) {
                        Some((_, num)) => o.advice = *num,
                        None => errx(&format!("invalid advice argument: '{s}'")),
                    }
                }
                b'd' => o.fd = parse_fd(arg.as_deref().unwrap()),
                b'l' => o.len = parse_size(arg.as_deref().unwrap(), "length"),
                b'o' => o.offset = parse_size(arg.as_deref().unwrap(), "offset"),
                b'V' => version(),
                _ => usage(),
            }
            i += 1;
            continue;
        }
        // short option cluster
        let mut j = 1usize;
        while j < b.len() {
            let c = b[j];
            match c {
                b'a' | b'd' | b'l' | b'o' => {
                    // required argument: rest of element or next argv
                    let argb: Vec<u8> = if j + 1 < b.len() {
                        b[j + 1..].to_vec()
                    } else {
                        i += 1;
                        if i >= args.len() {
                            gopt_err(&format!("option requires an argument -- '{}'", c as char));
                        }
                        args[i].clone()
                    };
                    match c {
                        b'a' => {
                            let s = String::from_utf8_lossy(&argb);
                            match fa::ADVICES.iter().find(|(n, _)| *n == s) {
                                Some((_, num)) => o.advice = *num,
                                None => errx(&format!("invalid advice argument: '{s}'")),
                            }
                        }
                        b'd' => o.fd = parse_fd(&argb),
                        b'l' => o.len = parse_size(&argb, "length"),
                        _ => o.offset = parse_size(&argb, "offset"),
                    }
                    j = b.len(); // argument consumed the rest
                }
                b'V' => version(),
                b'h' => usage(),
                _ => {
                    // invalid option — raw argv[0], then Try-line
                    let mut bytes = format!("{}: invalid option -- '", argv0_raw()).into_bytes();
                    bytes.push(c);
                    bytes.extend_from_slice(b"'\n");
                    use std::io::Write;
                    let _ = std::io::stderr().write_all(&bytes);
                    tryhelp_line();
                }
            }
            j += 1;
        }
        i += 1;
    }
    o
}

fn main() {
    let raw0 = env::args_os()
        .next()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "fadvise".to_string());
    let _ = ARGV0.set(raw0);
    let base = std::path::Path::new(argv0_raw())
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "fadvise".to_string());
    let _ = PROG.set(base);

    fa::init();
    let args: Vec<Vec<u8>> = env::args_os()
        .skip(1)
        .map(|a| a.as_bytes().to_vec())
        .collect();
    let o = getopt(&args);
    let nops = o.operands.len();

    // Post-getopt checks, in C order.
    if nops == 0 && o.fd == -1 {
        warnx_tryhelp("no file specified");
    }
    if nops > 0 && o.fd != -1 {
        warnx_tryhelp("specify either file descriptor or file name");
    }
    if nops > 1 {
        warnx_tryhelp("specify one file descriptor or file name");
    }

    let mut fd = o.fd;
    let mut do_close = false;
    if fd == -1 {
        // open(argv[optind], O_RDONLY)
        match fa::open_rdonly(&o.operands[0]) {
            Ok(f) => fd = f,
            Err(e) => err_errno(
                &format!("cannot open {}", String::from_utf8_lossy(&o.operands[0])),
                e,
            ),
        }
        do_close = true;
    }

    let rc = fa::posix_fadvise(fd, o.offset, o.len, o.advice);
    if rc != 0 {
        warnx(&format!("failed to advise: {}", fa::errno_str(rc)));
    }
    if do_close {
        fa::close_fd(fd);
    }
    exit(if rc == 0 { 0 } else { 1 });
}
