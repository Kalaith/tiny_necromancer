use macroquad::prelude::vec2;
use tiny_necromancer::state::*;
use tiny_necromancer::ui::*;

#[test]
fn world_grid_rect_is_large_enough_for_a_touch_first_map() {
    let rect = world_grid_rect();
    assert!(rect.w >= 700.0);
    assert!(rect.h >= 400.0);
}

#[test]
fn action_names_are_visible_and_stable() {
    assert_eq!(JobKind::Dig.label(), "Dig");
    assert_eq!(JobKind::Wood.label(), "Wood");
    assert_eq!(JobKind::Guard.label(), "Guard");
    assert_eq!(JobKind::Refine.label(), "Refine");
    assert_eq!(UndeadKind::BruteSkeleton.id(), "brute_skeleton");
}

#[test]
fn recovery_controls_have_touch_sized_targets() {
    let pause = pause_control_rect();
    let placement_cancel = placement_cancel_rect();

    assert!(pause.w >= 44.0 && pause.h >= 44.0);
    assert!(placement_cancel.w >= 44.0 && placement_cancel.h >= 44.0);
}

#[test]
fn domain_overlays_keep_zones_visible_and_toggle_independently() {
    let mut overlays = DomainOverlays::default();
    assert!(overlays.zones);
    assert!(!overlays.routes);
    assert!(!overlays.pressure);

    overlays.toggle(DomainOverlay::Routes);
    overlays.toggle(DomainOverlay::Pressure);
    overlays.toggle(DomainOverlay::Zones);

    assert!(!overlays.zones);
    assert!(overlays.routes);
    assert!(overlays.pressure);
}

#[test]
fn camera_gestures_belong_to_the_world_not_overlaid_controls() {
    let layout = UiLayout::for_dimensions_with_sheet(360.0, 640.0, Panel::None, true);

    assert!(!camera_input_owned(
        vec2(180.0, 260.0),
        &layout,
        Panel::None,
        false
    ));
    assert!(camera_input_owned(
        vec2(20.0, 96.0),
        &layout,
        Panel::None,
        false
    ));
    assert!(camera_input_owned(
        vec2(180.0, 604.0),
        &layout,
        Panel::None,
        false
    ));
}
