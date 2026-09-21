use macroquad::prelude::Rect;
use tiny_necromancer::ui::*;

#[test]
fn desktop_layout_preserves_the_world_first_canvas() {
    let layout = UiLayout::for_dimensions(1280.0, 720.0, Panel::None);

    assert!(!layout.compact);
    assert_eq!(layout.world_rect, Rect::new(0.0, 0.0, 1280.0, 720.0));
    assert_eq!(layout.sheet_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn compact_layout_keeps_world_and_sheet_inside_the_viewport() {
    let layout = UiLayout::for_dimensions(800.0, 600.0, Panel::None);

    assert!(layout.compact);
    assert!(layout.world_rect.bottom() <= 600.0);
    assert!(layout.sheet_rect.y >= layout.world_rect.bottom());
    assert_eq!(layout.sheet_rect.right(), 800.0);
    assert_eq!(layout.sheet_rect.bottom(), 600.0);
    assert!(layout.sheet_rect.h >= 272.0);
}

#[test]
fn collapsed_compact_layout_leaves_the_world_dominant() {
    let layout = UiLayout::for_dimensions_with_sheet(800.0, 600.0, Panel::None, true);

    assert!(layout.world_rect.h >= 500.0);
    assert!(layout.sheet_rect.h <= 80.0);
    assert!(layout.compact_sheet_toggle().is_none());
}

#[test]
fn expanded_compact_layout_exposes_a_visible_collapse_target() {
    let layout = UiLayout::for_dimensions_with_sheet(360.0, 640.0, Panel::Orders, false);

    let toggle = layout.compact_sheet_toggle().expect("collapse control");
    assert!(toggle.w >= 88.0 && toggle.h >= 44.0);
    assert!(toggle.bottom() <= layout.sheet_rect.y);
}

#[test]
fn management_sheets_grow_for_touch_sized_lists() {
    let layout = UiLayout::for_dimensions(800.0, 600.0, Panel::Orders);

    assert!(
        layout.sheet_rect.h
            > UiLayout::for_dimensions(800.0, 600.0, Panel::None)
                .sheet_rect
                .h
    );
    assert!(layout.sheet_rect.h >= 390.0);
    assert!(layout.world_rect.h >= 128.0);
}

#[test]
fn zone_editor_sheet_fits_storage_guidance_and_touch_controls() {
    let layout = UiLayout::for_dimensions(800.0, 600.0, Panel::Zones);

    assert!(layout.sheet_rect.h >= 360.0);
    assert!(layout.sheet_rect.bottom() <= 600.0);
    assert!(layout.world_rect.h >= 128.0);
}

#[test]
fn compact_camera_controls_are_touch_sized_and_inside_the_world() {
    let layout = UiLayout::for_dimensions(360.0, 640.0, Panel::None);

    for control in layout.compact_camera_controls() {
        assert!(control.w >= 44.0 && control.h >= 44.0);
        assert!(control.y >= layout.world_rect.y);
        assert!(control.bottom() <= layout.world_rect.bottom());
    }
}

#[test]
fn desktop_camera_controls_are_visible_and_touch_sized() {
    let layout = UiLayout::for_dimensions(1280.0, 720.0, Panel::None);

    for control in layout.camera_controls() {
        assert!(control.w >= 44.0 && control.h >= 44.0);
        assert!(control.right() <= layout.logical_width);
        assert!(control.bottom() <= layout.logical_height);
    }
    let help = layout.help_control().expect("desktop help route");
    assert!(help.w >= 44.0 && help.h >= 44.0);
}
