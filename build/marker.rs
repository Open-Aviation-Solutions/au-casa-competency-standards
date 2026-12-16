// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The labels the MOS numbers items with. Shared by `build.rs`, which checks
//! the references against them, and `tests/marker.rs`, which tests them, since
//! cargo does not run a build script's own tests.

/// The largest roman numeral written (MMMCMXCIX); beyond it `marker` fails.
const ROMAN_LIMIT: usize = 3999;

/// The label of the item at `index` (from 0) at `depth`: (a), (i), (A).
///
/// Letters follow Commonwealth drafting: `z` is followed by `za`, `zb`, ...
/// `zz`, then `zza`, and so on, never `aa`. Roman numerals run to 3999; past
/// that is an error rather than a made-up label.
pub fn marker(depth: usize, index: usize) -> Result<String, String> {
    match depth {
        0 => Ok(letters(b'a', index)),
        1 => roman(index + 1).ok_or_else(|| {
            format!(
                "no roman numeral for item {} (limit {ROMAN_LIMIT})",
                index + 1
            )
        }),
        _ => Ok(letters(b'A', index)),
    }
}

fn letters(base: u8, index: usize) -> String {
    if index < 26 {
        char::from(base + index as u8).to_string()
    } else {
        format!("{}{}", char::from(base + 25), letters(base, index - 26))
    }
}

fn roman(mut n: usize) -> Option<String> {
    if n == 0 || n > ROMAN_LIMIT {
        return None;
    }
    const TABLE: [(usize, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut s = String::new();
    for (value, text) in TABLE {
        while n >= value {
            s.push_str(text);
            n -= value;
        }
    }
    Some(s)
}
