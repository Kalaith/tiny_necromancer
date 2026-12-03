//! World-first cemetery composition. The map is always visible; panels explain the selected thing.

use crate::data::GameData;
use crate::engine::movement::MotionState;
use crate::state::{
    BuildingKind, GamePhase, GameSession, JobKind, Selection, Technology, UndeadKind, ZoneKind,
};
use macroquad::prelude::*;
use macroquad_toolkit::camera::CameraTransform;
use macroquad_toolkit::grid::TilePos;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{Pointer, VirtualUi};

pub mod animation;
mod buildings;
mod components;
mod domain;
mod hud;
mod layout;
mod market;
mod orders;
mod panels;
mod production;
mod research;
mod responsive;
mod settings;
mod world;
mod world_feedback;

pub use components::{pause_control_rect, placement_cancel_rect};
pub use responsive::{
    compact_nav_button_width, compact_nav_text_size, compact_policy_label, compact_zoom_in_enabled,
    compact_zoom_out_enabled, COMPACT_NAV_ENTRIES, COMPACT_NAV_GAP, COMPACT_NAV_MARGIN,
    COMPACT_NAV_MIN_BUTTON,
};

pub use components::world_grid_rect;
use components::{draw_event_modal, draw_phase_overlay, draw_placement_controls, selected_tile_at};
pub use layout::UiLayout;

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    None,
    Build,
    Orders,
    Undead,
    Research,
    Zones,
    Domain,
    Feed,
    Market,
    More,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainOverlay {
    Zones,
    Routes,
    Pressure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraZoom {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DomainOverlays {
    pub zones: bool,
    pub routes: bool,
    pub pressure: bool,
}

impl Default for DomainOverlays {
    fn default() -> Self {
        Self {
            zones: true,
            routes: false,
            pressure: false,
        }
    }
}

impl DomainOverlays {
    pub fn toggle(&mut self, overlay: DomainOverlay) {
        match overlay {
            DomainOverlay::Zones => self.zones = !self.zones,
            DomainOverlay::Routes => self.routes = !self.routes,
            DomainOverlay::Pressure => self.pressure = !self.pressure,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    NewGame,
    TogglePause,
    Save,
    Load,
    SelectWorker(usize),
    SelectTile(TilePos),
    SelectNecromancer,
    MoveNecromancer(TilePos),
    AssignJob(JobKind),
    ToggleAutomation,
    Raise(UndeadKind),
    BeginPlacement(BuildingKind),
    PlaceBuilding(TilePos),
    CancelPlacement,
    UnlockPlot,
    StudyBindings,
    StartResearch(Technology),
    SelectProductionRecipe(BuildingKind, crate::state::ProductionRecipeKind),
    StartProduction(BuildingKind),
    CancelProduction(BuildingKind),
    UpgradeBuilding(BuildingKind),
    ExecuteTrade,
    AcceptMarketContract,
    UseWardCharge,
    MovePriority(JobKind, i32),
    ToggleDomainOverlay(DomainOverlay),
    CycleStewardshipPolicy,
    CycleRoutePolicy(ZoneKind),
    TogglePanel(Panel),
    ToggleZone(ZoneKind),
    PaintZone(TilePos),
    PageFeed(i32),
    ResolveEvent(String),
    ZoomCamera(CameraZoom),
    CenterCamera,
    ClearSelection,
    ToggleCompactSheet,
    ToggleResearchTree,
    ToggleHelp,
    RevealSelection(Selection),
    OpenSettings,
    CloseSettings,
    ToggleFullscreen,
    ToggleReducedMotion,
    RetrySettingsSave,
    Quit,
}

pub struct UiContext<'a> {
    pub data: &'a GameData,
    pub session: &'a GameSession,
    pub save_exists: bool,
    pub camera: CameraTransform,
    pub ui: &'a VirtualUi,
    pub sprites: Option<&'a Texture2D>,
    pub title_background: Option<&'a Texture2D>,
    pub motions: &'a MotionState,
    pub animation_time: f32,
    pub panel: Panel,
    pub placement: Option<BuildingKind>,
    pub zone_mode: Option<ZoneKind>,
    pub domain_overlays: DomainOverlays,
    pub layout: UiLayout,
    pub touch_claimed: bool,
    pub sheet_collapsed: bool,
    pub feed_page: usize,
    pub research_tree_expanded: bool,
    pub help_dismissed: bool,
    pub settings: &'a macroquad_toolkit::settings::GameSettings,
    pub settings_open: bool,
    pub settings_error: Option<&'a str>,
}

pub fn draw_game_ui(ctx: UiContext<'_>) -> Vec<UiAction> {
    if ctx.layout.compact {
        return responsive::draw_compact_game_ui(ctx);
    }
    let pointer = Pointer::read(|point| ctx.ui.screen_to_ui(point));
    let pointer = if ctx.touch_claimed {
        pointer.suppressed()
    } else {
        pointer
    };
    let mut actions = Vec::new();
    world::draw_world_scene(&ctx);
    if ctx.settings_open {
        settings::draw_settings(&ctx, pointer, &mut actions);
        return actions;
    }
    if ctx.session.phase == GamePhase::MainMenu {
        draw_phase_overlay(&ctx, pointer, &mut actions);
        return actions;
    }
    if ctx.session.pressure.active_event.is_some() || ctx.session.phase == GamePhase::Paused {
        if let Some(event_id) = &ctx.session.pressure.active_event {
            draw_event_modal(&ctx, event_id, pointer, &mut actions);
        } else {
            draw_phase_overlay(&ctx, pointer, &mut actions);
        }
        return actions;
    }
    hud::draw_status_strip(&ctx, pointer, &mut actions);
    draw_desktop_camera_controls(&ctx, pointer, &mut actions);
    if ctx.panel == Panel::None {
        hud::draw_inspector(&ctx, pointer, &mut actions);
    }
    hud::draw_command_dock(&ctx, pointer, &mut actions);
    if ctx.panel == Panel::None {
        panels::draw_feed(&ctx, pointer, &mut actions);
    }
    if ctx.session.research.is_unlocked(Technology::Gravecraft)
        && ctx.panel == Panel::None
        && ctx.session.world.selected.is_none()
    {
        panels::draw_minimap(&ctx);
    }
    panels::draw_panel(&ctx, pointer, &mut actions);
    draw_placement_controls(&ctx, pointer, &mut actions);
    if pointer.released
        && ctx.session.phase == GamePhase::Playing
        && !ui_occludes(pointer.position, &ctx)
    {
        if let Some(tile) = selected_tile_at(&ctx, pointer.position) {
            if ctx.zone_mode.is_some() {
                actions.push(UiAction::PaintZone(tile));
            } else if ctx.placement.is_some() {
                actions.push(UiAction::PlaceBuilding(tile));
            } else if matches!(ctx.session.world.selected, Some(Selection::Necromancer)) {
                actions.push(UiAction::MoveNecromancer(tile));
            } else {
                actions.push(UiAction::SelectTile(tile));
            }
        }
    }
    actions
}

fn ui_occludes(point: Vec2, ctx: &UiContext<'_>) -> bool {
    if ctx.layout.compact {
        let camera_controls = ctx.layout.compact_camera_controls();
        return ctx.layout.contains_compact_sheet(point)
            || Rect::new(0.0, 0.0, ctx.layout.logical_width, 84.0).contains_point(point)
            || camera_controls
                .iter()
                .any(|control| control.contains_point(point))
            || Rect::new(ctx.layout.logical_width - 88.0, 8.0, 80.0, 48.0).contains_point(point)
            || ctx
                .layout
                .compact_sheet_toggle()
                .is_some_and(|toggle| toggle.contains_point(point));
    }
    let dock = Rect::new(298.0, 618.0, 684.0, 86.0);
    let camera_controls = ctx
        .layout
        .camera_controls()
        .iter()
        .any(|control| control.contains_point(point));
    let help_control = ctx
        .layout
        .help_control()
        .is_some_and(|control| control.contains_point(point));
    let inspector = if ctx.session.world.selected.is_some() && ctx.panel == Panel::None {
        Rect::new(952.0, 86.0, 310.0, 516.0)
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    };
    let panel = match ctx.panel {
        Panel::Research | Panel::Orders | Panel::Domain | Panel::Feed | Panel::Market => {
            Rect::new(238.0, 106.0, 680.0, 510.0)
        }
        Panel::Build | Panel::Undead => Rect::new(350.0, 460.0, 580.0, 146.0),
        Panel::Zones => {
            if ctx
                .session
                .research
                .is_unlocked(Technology::DomainStewardship)
            {
                Rect::new(350.0, 410.0, 580.0, 196.0)
            } else {
                Rect::new(350.0, 460.0, 580.0, 146.0)
            }
        }
        Panel::More => Rect::new(238.0, 106.0, 680.0, 510.0),
        Panel::None => Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    let feed = if ctx.panel != Panel::None {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    } else if crate::engine::alerts::collect(ctx.session, ctx.data).is_empty() {
        Rect::new(20.0, 554.0, 310.0, 120.0)
    } else {
        Rect::new(20.0, 490.0, 310.0, 184.0)
    };
    let minimap = if ctx.panel == Panel::None
        && ctx.session.world.selected.is_none()
        && ctx.session.research.is_unlocked(Technology::Gravecraft)
    {
        Rect::new(1050.0, 562.0, 190.0, 112.0)
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    };
    camera_controls
        || help_control
        || dock.contains_point(point)
        || inspector.contains_point(point)
        || panel.contains_point(point)
        || feed.contains_point(point)
        || minimap.contains_point(point)
        || Rect::new(0.0, 0.0, 1280.0, 84.0).contains_point(point)
        || pause_control_rect().contains_point(point)
        || placement_cancel_rect().contains_point(point)
        || ctx
            .layout
            .compact_sheet_toggle()
            .is_some_and(|toggle| toggle.contains_point(point))
}

pub fn camera_input_owned(point: Vec2, layout: &UiLayout, panel: Panel, selected: bool) -> bool {
    if layout.compact {
        return layout.contains_compact_sheet(point)
            || layout
                .compact_camera_controls()
                .iter()
                .any(|control| control.contains_point(point))
            || Rect::new(0.0, 0.0, layout.logical_width, 84.0).contains_point(point)
            || layout
                .compact_sheet_toggle()
                .is_some_and(|toggle| toggle.contains_point(point));
    }
    let dock = Rect::new(298.0, 618.0, 684.0, 86.0);
    let camera_controls = layout
        .camera_controls()
        .iter()
        .any(|control| control.contains_point(point));
    let help_control = layout
        .help_control()
        .is_some_and(|control| control.contains_point(point));
    let inspector = if selected {
        Rect::new(952.0, 86.0, 310.0, 516.0)
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    };
    let panel_rect = match panel {
        Panel::Research | Panel::Orders | Panel::Domain | Panel::Feed | Panel::Market => {
            Rect::new(238.0, 106.0, 680.0, 510.0)
        }
        Panel::Build | Panel::Undead => Rect::new(350.0, 460.0, 580.0, 146.0),
        Panel::Zones => Rect::new(350.0, 410.0, 580.0, 196.0),
        Panel::More => Rect::new(238.0, 106.0, 680.0, 510.0),
        Panel::None => Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    camera_controls
        || help_control
        || dock.contains_point(point)
        || inspector.contains_point(point)
        || panel_rect.contains_point(point)
        || Rect::new(20.0, 490.0, 310.0, 184.0).contains_point(point)
        || Rect::new(1050.0, 562.0, 190.0, 112.0).contains_point(point)
        || Rect::new(0.0, 0.0, LOGICAL_WIDTH, 84.0).contains_point(point)
        || pause_control_rect().contains_point(point)
        || placement_cancel_rect().contains_point(point)
}

fn draw_desktop_camera_controls(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
) {
    if ctx.session.phase != GamePhase::Playing {
        return;
    }
    let [zoom_in, zoom_out, recenter] = ctx.layout.camera_controls();
    let zoom = ctx.camera.zoom();
    if components::compact_virtual_button(
        zoom_in,
        "+",
        responsive::compact_zoom_in_enabled(zoom),
        ButtonTone::Secondary,
        16.0,
        pointer,
    ) {
        actions.push(UiAction::ZoomCamera(CameraZoom::In));
    }
    if components::compact_virtual_button(
        zoom_out,
        "-",
        responsive::compact_zoom_out_enabled(zoom),
        ButtonTone::Secondary,
        16.0,
        pointer,
    ) {
        actions.push(UiAction::ZoomCamera(CameraZoom::Out));
    }
    if components::compact_virtual_button(
        recenter,
        "Recenter",
        true,
        ButtonTone::Secondary,
        11.0,
        pointer,
    ) {
        actions.push(UiAction::CenterCamera);
    }
    if let Some(help) = ctx.layout.help_control() {
        if components::compact_virtual_button(
            help,
            "Help",
            true,
            ButtonTone::Secondary,
            11.0,
            pointer,
        ) {
            actions.push(UiAction::TogglePanel(Panel::More));
        }
    }
    draw_text_block(
        &format!("MAP {:.0}% · right-drag / wheel", zoom * 100.0),
        recenter.right() + 92.0,
        recenter.y + 14.0,
        260.0,
        16.0,
        10.0,
        0.0,
        dark::TEXT_DIM,
    );
}
