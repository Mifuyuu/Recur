//! Alone in its program, because it changes the zone of the whole program.
#[cfg(unix)]
#[test]
fn summer_time_counts_only_in_summer() {
    // The rule is written out, so that it works on computers without the list of zones.
    std::env::set_var("TZ", "EST5EDT,M3.2.0,M11.1.0");
    let hours = |ms: f64| recur_native::zone::offset(ms) / 3_600_000.0;
    assert_eq!(hours(1_767_268_800_000.0), -5.0, "1 January 2026");
    assert_eq!(hours(1_782_907_200_000.0), -4.0, "1 July 2026");
    // 8 March 2026 at 07:00 UTC, and the moment before.
    assert_eq!((hours(1_772_953_199_999.0), hours(1_772_953_200_000.0)), (-5.0, -4.0));
}
