// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The labels build.rs checks references against.

#[path = "../build/marker.rs"]
mod marker;

use marker::marker;

#[test]
fn letters_run_a_to_z_then_za_zb_as_the_mos_does() {
    assert_eq!(marker(0, 0).unwrap(), "a");
    assert_eq!(marker(0, 25).unwrap(), "z");
    assert_eq!(marker(0, 26).unwrap(), "za");
    assert_eq!(marker(0, 27).unwrap(), "zb");
    assert_eq!(marker(0, 51).unwrap(), "zz");
    assert_eq!(marker(0, 52).unwrap(), "zza");
    assert_eq!(marker(2, 25).unwrap(), "Z");
    assert_eq!(marker(2, 26).unwrap(), "ZA");
}

#[test]
fn roman_numerals_extend_past_xx_and_fail_clearly_at_the_limit() {
    assert_eq!(marker(1, 0).unwrap(), "i");
    assert_eq!(marker(1, 19).unwrap(), "xx");
    assert_eq!(marker(1, 20).unwrap(), "xxi");
    assert_eq!(marker(1, 38).unwrap(), "xxxix");
    assert_eq!(marker(1, 39).unwrap(), "xl");
    assert_eq!(marker(1, 3998).unwrap(), "mmmcmxcix");
    assert!(marker(1, 3999).unwrap_err().contains("3999"));
}
