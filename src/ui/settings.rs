//! Settings screen: a quiet utility opened from the title or pause menu.
//! Reads the current preferences and returns intents; `Game` applies and saves.

use super::components::virtual_button;
use super::{UiAction, UiContext};
use crate::state::GamePhase;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{touch_area, Pointer};

const CARD_MAX_WIDTH: f32 = 560.0;
const ROW_HEIGHT: f32 = 76.0;
const SWITCH_SIZE: Vec2 = vec2(60.0, 30.0);
const CARD_FILL: Color = Color::new(0.055, 0.06, 0.07, 0.98);
const ROW_HOVER: Color = Color::new(1.0, 1.0, 1.0, 0.04);
const DIVIDER: Color = Color::new(1.0, 1.0, 1.0, 0.08);

struct ToggleRow {
    title: &'static str,
    detail: &'static str,
    on: bool,
    action: UiAction,
}

pub(super) fn draw_settings(ctx: &UiContext<'_>, pointer: Pointer, actions: &mut Vec<UiAction>) {
    full_screen_overlay(0.62);
    let width = ctx.layout.logical_width;
    let height = ctx.layout.logical_height;
    let card_w = CARD_MAX_WIDTH.min(width - 32.0);
    let card_h = if ctx.settings_error.is_some() {
        452.0
    } else {
        404.0
    };
    let card = Rect::new(
        (width - card_w) * 0.5,
        ((height - card_h) * 0.5).max(16.0),
        card_w,
        card_h,
    );
    draw_surface(
        card,
        &SurfaceStyle::new(CARD_FILL).with_border(1.0, dark::ACCENT.with_alpha(0.55)),
    );
    let inner = Rect::new(card.x + 24.0, card.y, card.w - 48.0, card.h);

    draw_text_block(
        "Settings",
        inner.x,
        inner.y + 22.0,
        inner.w,
        34.0,
        28.0,
        0.0,
        dark::TEXT_BRIGHT,
    );
    draw_text_block(
        "Changes apply at once and are kept on this device.",
        inner.x,
        inner.y + 60.0,
        inner.w,
        20.0,
        13.0,
        0.0,
        dark::TEXT_DIM,
    );

    let mut y = inner.y + 98.0;
    let rows = [
        (
            "DISPLAY",
            ToggleRow {
                title: "Fullscreen",
                detail: FULLSCREEN_DETAIL,
                on: ctx.settings.fullscreen,
                action: UiAction::ToggleFullscreen,
            },
        ),
        (
            "MOTION",
            ToggleRow {
                title: "Reduced motion",
                detail: "Stills idle sway and glowing pulses.",
                on: ctx.settings.reduced_motion,
                action: UiAction::ToggleReducedMotion,
            },
        ),
    ];
    for (section, row) in rows {
        draw_text_block(section, inner.x, y, inner.w, 16.0, 11.0, 0.0, dark::ACCENT);
        y += 20.0;
        if draw_toggle_row(Rect::new(inner.x, y, inner.w, ROW_HEIGHT), &row, pointer) {
            actions.push(row.action);
        }
        y += ROW_HEIGHT + 14.0;
    }

    if let Some(error) = ctx.settings_error {
        draw_save_failure(inner, y, error, pointer, actions);
    }

    let back_label = if ctx.session.phase == GamePhase::MainMenu {
        "Back to title"
    } else {
        "Back to pause"
    };
    let back = Rect::new(inner.x, card.bottom() - 72.0, inner.w, 48.0);
    if virtual_button(back, back_label, true, ButtonTone::Primary, pointer) {
        actions.push(UiAction::CloseSettings);
    }
}

#[cfg(target_arch = "wasm32")]
const FULLSCREEN_DETAIL: &str = "Your browser may ask first. Esc leaves.";
#[cfg(not(target_arch = "wasm32"))]
const FULLSCREEN_DETAIL: &str = "Fill the screen instead of a window.";

/// The whole row is the tap target; the switch and On/Off label show state
/// without relying on colour alone.
fn draw_toggle_row(rect: Rect, row: &ToggleRow, pointer: Pointer) -> bool {
    let hit = touch_area(rect);
    if pointer.hovering && hit.contains(pointer.position) {
        draw_rectangle(rect.x - 8.0, rect.y, rect.w + 16.0, rect.h, ROW_HOVER);
    }
    draw_line(rect.x, rect.y, rect.right(), rect.y, 1.0, DIVIDER);
    let text_w = rect.w - SWITCH_SIZE.x - 56.0;
    draw_text_block(
        row.title,
        rect.x,
        rect.y + 12.0,
        text_w,
        22.0,
        18.0,
        0.0,
        dark::TEXT_BRIGHT,
    );
    draw_text_block(
        row.detail,
        rect.x,
        rect.y + 36.0,
        text_w,
        34.0,
        12.0,
        2.0,
        dark::TEXT_DIM,
    );
    let switch = Rect::new(
        rect.right() - SWITCH_SIZE.x,
        rect.y + (rect.h - SWITCH_SIZE.y) * 0.5,
        SWITCH_SIZE.x,
        SWITCH_SIZE.y,
    );
    draw_switch(switch, row.on);
    draw_text_right(
        if row.on { "On" } else { "Off" },
        switch.x - 10.0,
        switch.y + 21.0,
        TextStyle::new(14.0, if row.on { dark::TEXT } else { dark::TEXT_DIM }),
    );
    pointer.released_on(hit)
}

fn draw_switch(rect: Rect, on: bool) {
    let track = if on {
        dark::POSITIVE.with_alpha(0.85)
    } else {
        Color::new(0.22, 0.23, 0.26, 1.0)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, track);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        Color::new(1.0, 1.0, 1.0, 0.18),
    );
    let knob = rect.h - 8.0;
    let knob_x = if on {
        rect.right() - knob - 4.0
    } else {
        rect.x + 4.0
    };
    draw_rectangle(knob_x, rect.y + 4.0, knob, knob, dark::TEXT_BRIGHT);
}

fn draw_save_failure(
    inner: Rect,
    y: f32,
    error: &str,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
) {
    let retry_w = 112.0;
    draw_text_block(
        &format!("Not saved: {error}"),
        inner.x,
        y,
        inner.w - retry_w - 12.0,
        40.0,
        13.0,
        2.0,
        dark::NEGATIVE,
    );
    if virtual_button(
        Rect::new(inner.right() - retry_w, y - 4.0, retry_w, 44.0),
        "Retry save",
        true,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::RetrySettingsSave);
    }
}
