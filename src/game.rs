//! Runtime orchestration: input intents, simulation ticks, persistence, and feedback.

use crate::data::GameData;
use crate::engine::{self, movement};
use crate::name_generator::NameGenerator;
use crate::state::{BuildingKind, GamePhase, GameSession, Selection, ZoneKind};
use crate::ui::animation::AnimationClock;
use crate::ui::{self, DomainOverlays, Panel, UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::camera::{CameraBounds, CameraBoundsPolicy, CameraTransform};
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::input::{TouchGesture, TouchGestureFrame};
use macroquad_toolkit::notifications::{
    NotificationAnchor, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::prelude::{begin_virtual_ui_frame, dark, end_virtual_ui_frame, InputState};
use macroquad_toolkit::settings::GameSettings;
use macroquad_toolkit::ui::VirtualUi;

mod actions;
mod capture;
mod preferences;

pub struct Game {
    data: GameData,
    session: GameSession,
    name_generator: NameGenerator,
    assets: AssetManager,
    notifications: NotificationManager,
    camera: CameraTransform,
    camera_drag: Option<Vec2>,
    camera_focus_pending: bool,
    touch_gesture: TouchGesture,
    touch_camera_owned: bool,
    touch_claimed: bool,
    events: EventBus<UiAction>,
    save_exists: bool,
    tick_accumulator: f32,
    motions: movement::MotionState,
    animation: AnimationClock,
    panel: Panel,
    sheet_collapsed: bool,
    feed_page: usize,
    research_tree_expanded: bool,
    help_dismissed: bool,
    placement: Option<BuildingKind>,
    zone_mode: Option<ZoneKind>,
    domain_overlays: DomainOverlays,
    settings: GameSettings,
    settings_open: bool,
    settings_error: Option<String>,
}

const DEFAULT_CAMERA_ZOOM: f32 = 1.15;

pub fn selection_for_tile(
    session: &GameSession,
    motions: &movement::MotionState,
    tile: macroquad_toolkit::grid::TilePos,
) -> Selection {
    if let Some((index, _)) = session
        .workforce
        .workers
        .iter()
        .enumerate()
        .find(|(_, worker)| {
            worker.position == tile || motions.worker_occupies_tile(worker.id, tile)
        })
    {
        Selection::Worker(index)
    } else if session.world.necromancer_position == tile || motions.necromancer_occupies_tile(tile)
    {
        Selection::Necromancer
    } else if let Some((index, _)) =
        session
            .world
            .buildings
            .iter()
            .enumerate()
            .find(|(_, building)| {
                tile.x >= building.position.x
                    && tile.x < building.position.x + building.width
                    && tile.y >= building.position.y
                    && tile.y < building.position.y + building.height
            })
    {
        Selection::Building(index)
    } else if let Some(plot) = session
        .world
        .plots
        .iter()
        .find(|plot| plot.position == tile && plot.status != crate::state::PlotStatus::Locked)
    {
        Selection::Grave(plot.id)
    } else {
        Selection::Ground(tile)
    }
}

impl Game {
    pub fn analytics_playing(&self) -> bool {
        self.session.phase == crate::state::GamePhase::Playing
    }

    pub async fn new() -> Self {
        let data = GameData::load()
            .unwrap_or_else(|error| panic!("Tiny Necromancer data failed validation: {error}"));
        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(16, 16, Color::new(0.22, 0.12, 0.28, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        assets.load_texture_configs(&data.texture_manifest).await;
        let notifications = NotificationManager::new();
        let session = GameSession::new(&data.config);
        let name_generator = NameGenerator::new();
        let motions = movement::MotionState::new(&session);
        let camera =
            CameraTransform::new(Vec2::ZERO, DEFAULT_CAMERA_ZOOM).expect("valid initial camera");
        let mut game = Self {
            data,
            session,
            name_generator,
            assets,
            notifications,
            camera,
            camera_drag: None,
            camera_focus_pending: true,
            touch_gesture: TouchGesture::new(),
            touch_camera_owned: false,
            touch_claimed: false,
            events: EventBus::new(),
            save_exists: false,
            tick_accumulator: 0.0,
            motions,
            animation: AnimationClock::default(),
            panel: Panel::None,
            sheet_collapsed: true,
            feed_page: 0,
            research_tree_expanded: false,
            help_dismissed: false,
            placement: None,
            zone_mode: None,
            domain_overlays: DomainOverlays::default(),
            settings: GameSettings::default(),
            settings_open: false,
            settings_error: None,
        };
        game.refresh_save_state();
        game
    }

    pub fn update(&mut self, dt: f32) {
        let frame_dt = dt.min(0.1);
        self.name_generator.poll(frame_dt);
        let input = InputState::capture();
        if input.escape_pressed {
            if self.settings_open {
                self.events.push(UiAction::CloseSettings);
            } else if self.placement.is_some() || self.zone_mode.is_some() {
                self.events.push(UiAction::CancelPlacement);
            } else if self.panel != Panel::None {
                self.events.push(UiAction::TogglePanel(Panel::None));
            } else {
                self.events.push(UiAction::TogglePause);
            }
        }
        if is_key_pressed(KeyCode::S) && !self.settings_open {
            self.events.push(UiAction::Save);
        }
        if is_key_pressed(KeyCode::L) && !self.settings_open {
            self.events.push(UiAction::Load);
        }
        self.update_camera();
        for action in self.events.drain().collect::<Vec<_>>() {
            self.apply_action(action);
        }
        if self.session.phase == GamePhase::Playing && self.session.pressure.active_event.is_none()
        {
            self.tick_accumulator += frame_dt;
            while self.tick_accumulator >= self.data.config.tick_seconds {
                self.tick_accumulator -= self.data.config.tick_seconds;
                let report = engine::simulate_tick(
                    &mut self.session,
                    &self.data,
                    self.data.config.tick_seconds,
                );
                for message in report.messages {
                    self.notifications.info(message);
                }
                if report.became_victorious {
                    self.notifications.success(&self.data.text.victory);
                }
            }
        }
        let frozen =
            self.session.phase == GamePhase::Paused || self.session.pressure.active_event.is_some();
        self.motions.update(&self.session, frame_dt, frozen);
        self.animation
            .update(frame_dt, frozen || self.settings.reduced_motion);
        self.notifications.update(frame_dt);
    }

    fn update_camera(&mut self) {
        let compact = ui::UiLayout::current(self.panel).compact;
        let viewport = if compact {
            VirtualUi::responsive()
        } else {
            VirtualUi::new(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT)
        };
        let sheet_is_collapsed = self.sheet_collapsed
            && self.panel == Panel::None
            && self.session.phase != GamePhase::Paused;
        let layout = ui::UiLayout::for_dimensions_with_sheet(
            viewport.logical_width,
            viewport.logical_height,
            self.panel,
            sheet_is_collapsed,
        );
        let mouse = viewport.mouse_position();
        let rect = layout.world_rect;
        let tile_size = (rect.w / self.session.world_width() as f32)
            .min(rect.h / self.session.world_height() as f32);
        if self.camera_focus_pending && self.session.phase != GamePhase::MainMenu {
            let focus = self.camera_focus_target(tile_size);
            self.camera =
                CameraTransform::new(focus, self.camera.zoom()).expect("valid focused camera");
            self.camera_focus_pending = false;
        }
        let touch_frame = self.touch_gesture.update();
        if self.settings_open {
            self.touch_claimed = false;
            self.touch_camera_owned = false;
            self.camera_drag = None;
            return;
        }
        self.touch_claimed = false;
        if touch_frame.active {
            let frame = TouchGestureFrame {
                pan: touch_frame.pan / viewport.scale,
                center: viewport.screen_to_ui(touch_frame.center),
                ..touch_frame
            };
            if !self.touch_camera_owned && frame.claimed {
                self.touch_camera_owned = rect.contains(frame.center)
                    && !ui::camera_input_owned(
                        frame.center,
                        &layout,
                        self.panel,
                        self.session.world.selected.is_some(),
                    );
            }
            if self.touch_camera_owned && frame.claimed {
                self.camera.apply_gesture(rect, &frame, (0.75, 1.5));
            }
            self.touch_claimed = frame.claimed;
        } else {
            self.touch_claimed = touch_frame.claimed;
            self.touch_camera_owned = false;
        }
        if rect.contains(mouse) {
            if is_mouse_button_pressed(MouseButton::Right) {
                self.camera_drag = Some(mouse);
            }
            if is_mouse_button_down(MouseButton::Right) {
                if let Some(last) = self.camera_drag.replace(mouse) {
                    self.camera.pan_screen(mouse - last);
                }
            } else {
                self.camera_drag = None;
            }
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                self.camera
                    .zoom_at(rect, mouse, 1.1_f32.powf(wheel), (0.75, 1.5));
            }
        } else {
            self.camera_drag = None;
        }
        let map_half = vec2(
            self.session.world_width() as f32 * tile_size * 0.5,
            self.session.world_height() as f32 * tile_size * 0.5,
        );
        self.camera.constrain(
            rect,
            CameraBounds::new(-map_half, map_half),
            CameraBoundsPolicy::KeepVisible { pixels: 0.0 },
        );
    }

    fn camera_focus_target(&self, tile_size: f32) -> Vec2 {
        let tile = match self.session.world.selected {
            Some(Selection::Grave(index)) => self
                .session
                .world
                .plots
                .get(index)
                .map(|plot| plot.position),
            Some(Selection::Worker(index)) => self
                .session
                .workforce
                .workers
                .get(index)
                .map(|worker| worker.position),
            Some(Selection::Building(index)) => self
                .session
                .world
                .buildings
                .get(index)
                .map(|building| building.position),
            Some(Selection::Ground(tile)) => Some(tile),
            Some(Selection::Necromancer) => Some(self.session.world.necromancer_position),
            None => Some(self.session.world.stockpile_position()),
        }
        .unwrap_or_else(|| self.session.world.stockpile_position());
        let map_center = vec2(
            self.session.world_width() as f32 * 0.5,
            self.session.world_height() as f32 * 0.5,
        );
        (vec2(tile.x as f32 + 0.5, tile.y as f32 + 0.5) - map_center) * tile_size
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);
        let compact = ui::UiLayout::current(self.panel).compact;
        let virtual_ui = if compact {
            let virtual_ui = VirtualUi::responsive();
            virtual_ui.begin();
            virtual_ui
        } else {
            begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT)
        };
        let sheet_is_collapsed = self.sheet_collapsed
            && self.panel == Panel::None
            && self.session.phase != GamePhase::Paused;
        let layout = ui::UiLayout::for_dimensions_with_sheet(
            virtual_ui.logical_width,
            virtual_ui.logical_height,
            self.panel,
            sheet_is_collapsed,
        );
        let ctx = UiContext {
            data: &self.data,
            session: &self.session,
            save_exists: self.save_exists,
            camera: self.camera,
            ui: &virtual_ui,
            sprites: self.assets.get_texture("cemetery_sprites"),
            title_background: self.assets.get_texture("title_background"),
            motions: &self.motions,
            animation_time: self.animation.elapsed(),
            panel: self.panel,
            placement: self.placement,
            zone_mode: self.zone_mode,
            domain_overlays: self.domain_overlays,
            layout,
            touch_claimed: self.touch_claimed,
            sheet_collapsed: self.sheet_collapsed,
            feed_page: self.feed_page,
            research_tree_expanded: self.research_tree_expanded,
            help_dismissed: self.help_dismissed,
            settings: &self.settings,
            settings_open: self.settings_open,
            settings_error: self.settings_error.as_deref(),
        };
        for action in ui::draw_game_ui(ctx) {
            self.events.push(action);
        }
        end_virtual_ui_frame();
        self.notifications.draw_with_config_and_offset(
            &NotificationRenderConfig {
                anchor: NotificationAnchor::TopLeft,
                margin: 16.0,
                width: 220.0,
                row_height: 44.0,
                padding: 8.0,
                font_size: 12.0,
                ..Default::default()
            },
            vec2(0.0, 160.0),
        );
    }
}
