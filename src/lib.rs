// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-fadvise engine — a faithful port of util-linux 2.41.3
//! `sys-utils/fadvise.c`.
//!
//! Thin `posix_fadvise(2)` wrapper: file-or-fd operand validation,
//! `ul_parse_size` for `-l`/`-o`, `strtos32` for `-d`, and the
//! errno-valued `posix_fadvise` return convention.

#![warn(missing_docs)]

/// POSIX_FADV_* advice numbers.
pub mod advice {
    /// `POSIX_FADV_NORMAL`.
    pub const NORMAL: i32 = 0;
    /// `POSIX_FADV_SEQUENTIAL`.
    pub const SEQUENTIAL: i32 = 1;
    /// `POSIX_FADV_RANDOM`.
    pub const RANDOM: i32 = 2;
    /// `POSIX_FADV_NOREUSE`.
    pub const NOREUSE: i32 = 3;
    /// `POSIX_FADV_WILLNEED`.
    pub const WILLNEED: i32 = 4;
    /// `POSIX_FADV_DONTNEED`.
    pub const DONTNEED: i32 = 5;
}

/// The `advices[]` table from fadvise.c, in declaration order.
pub const ADVICES: &[(&str, i32)] = &[
    ("normal", advice::NORMAL),
    ("sequential", advice::SEQUENTIAL),
    ("random", advice::RANDOM),
    ("noreuse", advice::NOREUSE),
    ("willneeded", advice::WILLNEED),
    ("dontneed", advice::DONTNEED),
];

/// `posix_fadvise(fd, offset, len, advice)` — returns 0 or an errno
/// value (the POSIX convention: the error number itself, not -1).
pub fn posix_fadvise(fd: i32, offset: i64, len: i64, adv: i32) -> i32 {
    // SAFETY: plain libc call; fd validity is the caller's concern,
    // matching the C code which passes the raw fd through.
    unsafe { libc::posix_fadvise(fd, offset, len, adv) }
}

/// `strerror(3)` text for an errno value.
pub fn errno_str(e: i32) -> String {
    // SAFETY: strerror returns a pointer to a static/thread-local
    // buffer; contents are copied out immediately.
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            String::new()
        } else {
            std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

/// C-locale `isspace` (includes `\v`).
fn is_space_c(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// `ul_strtos64(str, &num, 10)` — signed `strtoimax` whole-string parse.
///
/// Returns `Ok(i64)` or `Err(errno)`: `EINVAL` for empty/junk input,
/// `ERANGE` for i64 overflow.
fn parse_i64(s: &str) -> Result<i64, i32> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return Err(libc::EINVAL);
    }
    let mut i = 0;
    while i < bytes.len() && is_space_c(bytes[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        neg = bytes[i] == b'-';
        i += 1;
    }
    let mut mag: u128 = 0;
    let mut digits = false;
    let mut overflow = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        digits = true;
        mag = mag
            .saturating_mul(10)
            .saturating_add((bytes[i] - b'0') as u128);
        if mag > (i64::MAX as u128) + 1 {
            overflow = true;
        }
        i += 1;
    }
    if !digits || i != bytes.len() {
        return Err(libc::EINVAL);
    }
    if overflow {
        return Err(libc::ERANGE);
    }
    let limit_pos = i64::MAX as u128;
    let limit_neg = limit_pos + 1;
    if neg {
        if mag > limit_neg {
            return Err(libc::ERANGE);
        }
        if mag == limit_neg {
            return Ok(i64::MIN);
        }
        Ok(-(mag as i64))
    } else if mag > limit_pos {
        Err(libc::ERANGE)
    } else {
        Ok(mag as i64)
    }
}

/// `strtos32_or_err` → `str2num_or_err(s, 10, err, INT32_MIN, INT32_MAX)`.
///
/// Returns `Ok(i32)` or `Err(errno)` where `EINVAL` maps to the `errx`
/// (no suffix) path and `ERANGE` to `err` (strerror suffix).
pub fn parse_i32(s: &str) -> Result<i32, i32> {
    let v = parse_i64(s)?;
    if v < i32::MIN as i64 || v > i32::MAX as i64 {
        return Err(libc::ERANGE);
    }
    Ok(v as i32)
}

// ------------------------------------------------------------------
// ul_parse_size port with errno reporting (strtosize_or_err)
// ------------------------------------------------------------------

const EINVAL: i32 = libc::EINVAL;
const ERANGE: i32 = libc::ERANGE;

fn digit_val(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'f' => Some((c - b'a' + 10) as u32),
        b'A'..=b'F' => Some((c - b'A' + 10) as u32),
        _ => None,
    }
}

fn strtoumax_base0(s: &[u8], start: usize) -> Result<(u64, usize), i32> {
    // strtoumax(str, &end, 0): ws, optional sign, 0x hex / 0 octal /
    // decimal. Overflow -> UINT64_MAX(+sign) and ERANGE.
    let mut i = start;
    while i < s.len() && (s[i] as char).is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    // base detection
    let (base, mut j): (u32, usize) = if i + 1 < s.len() && s[i] == b'0' {
        if matches!(s[i + 1], b'x' | b'X') {
            // hex only if a hex digit follows the prefix; else the
            // leading '0' is an octal digit and 'x' ends the number
            let mut k = i + 2;
            let mut any = false;
            while k < s.len() && digit_val(s[k]).is_some() {
                any = true;
                k += 1;
            }
            if any {
                (16, i + 2)
            } else {
                (8, i) // consume just the '0'
            }
        } else {
            (8, i) // leading 0 -> octal; '0' itself is a digit
        }
    } else {
        (10, i)
    };
    let mut val: u64 = 0;
    let mut any = false;
    let mut overflow = false;
    while j < s.len() {
        let d = match digit_val(s[j]) {
            Some(d) if d < base => d,
            _ => break,
        };
        any = true;
        match val
            .checked_mul(base as u64)
            .and_then(|v| v.checked_add(d as u64))
        {
            Some(v) => val = v,
            None => overflow = true,
        }
        j += 1;
    }
    if !any {
        return Ok((0, start)); // end == str
    }
    if overflow {
        return Err(ERANGE);
    }
    if neg {
        val = val.wrapping_neg();
    }
    Ok((val, j))
}

fn do_scale_by_power(x: &mut u64, base: u64, power: u32) -> Result<(), i32> {
    for _ in 0..power {
        if u64::MAX / base < *x {
            return Err(ERANGE);
        }
        *x *= base;
    }
    Ok(())
}

/// `ul_parse_size` — returns Ok(value) or Err(errno).
pub fn parse_size(s: &str) -> Result<u64, i32> {
    // leading '-' check: skip isspace + '\v' like C
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() && (b[i] as char).is_ascii_whitespace() || (i < b.len() && b[i] == 0x0b) {
        i += 1;
    }
    // C checks *(str) after skipping only isspace()? Re-check: fallocate
    // port skipped ascii whitespace + VT. ul_parse_size does:
    //   while (isspace(*str)) str++;  then if (*str == '-') EINVAL
    // isspace includes VT. Keep the same trim.
    let t = &s[i..];
    if t.starts_with('-') {
        return Err(EINVAL);
    }
    let s_bytes = s.as_bytes();
    let (mut x, mut p) = strtoumax_base0(s_bytes, 0)?;
    // end == str -> no conversion
    if p == 0 {
        return Err(EINVAL);
    }
    if p >= s_bytes.len() {
        return Ok(x);
    }

    let suf = b"KMGTPEZY";
    let suf2 = b"kmgtpezy";
    let mut frac: u64 = 0;
    let mut frac_zeros = 0usize;
    let mut base: u64 = 1024;
    let mut rc: i32 = 0;

    // check_suffix loop
    loop {
        // *(p+1)=='i' && (*(p+2)=='B'||'b') && !*(p+3)
        let p1 = s_bytes.get(p + 1).copied();
        let p2 = s_bytes.get(p + 2).copied();
        let p3 = s_bytes.get(p + 3).copied();
        if p1 == Some(b'i') && matches!(p2, Some(b'B') | Some(b'b')) && p3.is_none() {
            base = 1024;
        } else if matches!(p1, Some(b'B') | Some(b'b')) && p2.is_none() {
            base = 1000;
        } else if p1.is_some() {
            // decimal point check: localeconv()->decimal_point == "."
            if frac == 0 && s_bytes[p] == b'.' {
                let mut f = p + 1;
                while f < s_bytes.len() && s_bytes[f] == b'0' {
                    frac_zeros += 1;
                    f += 1;
                }
                if f < s_bytes.len() && s_bytes[f].is_ascii_digit() {
                    let (fv, fe) = strtoumax_base0(s_bytes, f)?;
                    frac = fv;
                    f = fe;
                    p = f;
                } else {
                    p = f;
                }
                if frac != 0 && (p >= s_bytes.len()) {
                    return Err(EINVAL); // frac without suffix
                }
                continue; // goto check_suffix
            }
            return Err(EINVAL); // unexpected suffix
        }
        // single suffix letter
        let c = s_bytes[p];
        let pwr = suf
            .iter()
            .position(|&k| k == c)
            .or_else(|| suf2.iter().position(|&k| k == c));
        match pwr {
            Some(pos) => {
                let pwr = pos as u32 + 1;
                if let Err(e) = do_scale_by_power(&mut x, base, pwr) {
                    rc = e;
                }
                if frac != 0 && pwr != 0 {
                    let mut frac_base: u64 = 1;
                    let _ = do_scale_by_power(&mut frac_base, base, pwr);
                    let mut frac_div: u64 = 10;
                    let mut frac_poz: u64 = 1;
                    while frac_div < frac {
                        if frac_div <= u64::MAX / 10 {
                            frac_div *= 10;
                        } else {
                            frac /= 10;
                        }
                    }
                    for _ in 0..frac_zeros {
                        if frac_div <= u64::MAX / 10 {
                            frac_div *= 10;
                        } else {
                            frac /= 10;
                        }
                    }
                    loop {
                        let seg = frac % 10;
                        let seg_div = frac_div / frac_poz;
                        frac /= 10;
                        frac_poz = frac_poz.wrapping_mul(10);
                        if seg != 0 && seg_div / seg != 0 {
                            x = x.wrapping_add(frac_base / (seg_div / seg));
                        }
                        if frac == 0 {
                            break;
                        }
                    }
                }
                if rc != 0 {
                    return Err(rc);
                }
                return Ok(x);
            }
            None => return Err(EINVAL),
        }
    }
}
/// `strtosize_or_err` → `ul_parse_size`; failures always carry an
/// errno (`ul_parse_size` sets it), matching `strtosize_or_err`'s
/// unconditional `err()` path.
pub fn parse_size_arg(s: &str) -> Result<i64, i32> {
    parse_size(s).map(|v| v as i64)
}

/// Apply the locale from the environment (`setlocale(LC_ALL, "")`).
pub fn init() {
    // SAFETY: setlocale is a plain libc call.
    unsafe {
        libc::setlocale(libc::LC_ALL, c"".as_ptr());
    }
}

/// `open(path, O_RDONLY)` — returns fd or errno.
pub fn open_rdonly(path: &[u8]) -> Result<i32, i32> {
    use std::ffi::CString;
    let c = CString::new(path).unwrap_or_default();
    // SAFETY: plain libc open; c is NUL-terminated.
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY) };
    if fd < 0 {
        // SAFETY: __errno_location is the thread-local errno accessor.
        Err(unsafe { *libc::__errno_location() })
    } else {
        Ok(fd as i32)
    }
}

/// `close(fd)` — return value ignored, as upstream.
pub fn close_fd(fd: i32) {
    // SAFETY: plain libc close.
    unsafe {
        libc::close(fd);
    }
}
