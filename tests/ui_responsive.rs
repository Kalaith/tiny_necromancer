use tiny_necromancer::state::*;
use tiny_necromancer::ui::*;

#[test]
fn narrow_navigation_keeps_four_touch_targets_inside_the_canvas() {
    let width = 360.0;
    let button_width = compact_nav_button_width(width);
    let occupied = COMPACT_NAV_MARGIN
        + COMPACT_NAV_GAP * (COMPACT_NAV_ENTRIES - 1.0)
        + button_width * COMPACT_NAV_ENTRIES;

    assert!(button_width >= COMPACT_NAV_MIN_BUTTON);
    assert!(occupied <= width);
    assert_eq!(compact_nav_text_size(button_width), 12.0);
}

#[test]
fn wider_compact_navigation_keeps_full_labels() {
    let button_width = compact_nav_button_width(800.0);

    assert!(button_width >= 56.0);
    assert_eq!(compact_nav_text_size(button_width), 12.0);
}

#[test]
fn compact_navigation_keeps_stable_labels_at_minimum_width() {
    let width = 360.0;
    let button_width = compact_nav_button_width(width);
    let occupied = COMPACT_NAV_MARGIN
        + COMPACT_NAV_GAP * (COMPACT_NAV_ENTRIES - 1.0)
        + button_width * COMPACT_NAV_ENTRIES;

    assert!(button_width >= 72.0);
    assert!(occupied <= width);
    assert_eq!(COMPACT_NAV_ENTRIES, 4.0);
}

#[test]
fn zoom_buttons_stop_at_camera_limits() {
    assert!(!compact_zoom_out_enabled(0.75));
    assert!(compact_zoom_in_enabled(1.0));
    assert!(compact_zoom_out_enabled(1.0));
    assert!(!compact_zoom_in_enabled(1.5));
}

#[test]
fn compact_policy_labels_explain_each_stewardship_mode() {
    assert_eq!(
        compact_policy_label(StewardshipPolicy::Balanced),
        "Policy · Balanced · shared priorities"
    );
    assert_eq!(
        compact_policy_label(StewardshipPolicy::Secure),
        "Policy · Secure · patrol first"
    );
    assert_eq!(
        compact_policy_label(StewardshipPolicy::Harvest),
        "Policy · Harvest · marked gaps first"
    );
}
