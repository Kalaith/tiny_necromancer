//! Viewport geometry shared by desktop and compact touch layouts.

use super::{Panel, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::{screen_height, screen_width, Rect};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiLayout {
    pub logical_width: f32,
    pub logical_height: f32,
    pub compact: bool,
    pub world_rect: Rect,
    pub sheet_rect: Rect,
}

impl UiLayout {
    pub fn current(panel: Panel) -> Self {
        Self::for_dimensions(screen_width(), screen_height(), panel)
    }

    pub fn for_dimensions(width: f32, height: f32, panel: Panel) -> Self {
        Self::for_dimensions_with_sheet(width, height, panel, false)
    }

    pub fn for_dimensions_with_sheet(
        width: f32,
        height: f32,
        panel: Panel,
        sheet_collapsed: bool,
    ) -> Self {
        let compact = width < 1180.0 || height < 690.0;
        if !compact {
            return Self {
                logical_width: LOGICAL_WIDTH,
                logical_height: LOGICAL_HEIGHT,
                compact: false,
                world_rect: Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT),
                sheet_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            };
        }
        if sheet_collapsed {
            let sheet_height = 76.0_f32.min(height - 96.0).max(64.0);
            let sheet_y = (height - sheet_height).max(84.0);
            return Self {
                logical_width: width,
                logical_height: height,
                compact: true,
                world_rect: Rect::new(0.0, 0.0, width, sheet_y),
                sheet_rect: Rect::new(0.0, sheet_y, width, height - sheet_y),
            };
        }
        let management = matches!(
            panel,
            Panel::Orders
                | Panel::Research
                | Panel::Zones
                | Panel::Domain
                | Panel::Feed
                | Panel::Market
                | Panel::More
        );
        let preferred_sheet_height = if management {
            (height * 0.62).max(390.0)
        } else {
            height * 0.46
        };
        let sheet_height = preferred_sheet_height
            .clamp(if management { 300.0 } else { 260.0 }, 390.0)
            .min(height - 128.0);
        let sheet_y = (height - sheet_height).max(128.0);
        Self {
            logical_width: width,
            logical_height: height,
            compact: true,
            world_rect: Rect::new(0.0, 0.0, width, sheet_y),
            sheet_rect: Rect::new(0.0, sheet_y, width, height - sheet_y),
        }
    }

    pub fn contains_compact_sheet(&self, point: macroquad::prelude::Vec2) -> bool {
        self.compact && self.sheet_rect.contains(point)
    }

    pub fn compact_camera_controls(&self) -> [Rect; 3] {
        let y = (self.world_rect.bottom() - 52.0).clamp(84.0, 94.0);
        [
            Rect::new(12.0, y, 44.0, 44.0),
            Rect::new(60.0, y, 44.0, 44.0),
            Rect::new(112.0, y, 80.0, 44.0),
        ]
    }

    pub fn camera_controls(&self) -> [Rect; 3] {
        if self.compact {
            self.compact_camera_controls()
        } else {
            [
                Rect::new(20.0, 88.0, 44.0, 44.0),
                Rect::new(68.0, 88.0, 44.0, 44.0),
                Rect::new(116.0, 88.0, 96.0, 44.0),
            ]
        }
    }

    pub fn help_control(&self) -> Option<Rect> {
        (!self.compact).then_some(Rect::new(224.0, 88.0, 72.0, 44.0))
    }

    pub fn compact_sheet_toggle(&self) -> Option<Rect> {
        if !self.compact || self.sheet_rect.h <= 80.0 {
            return None;
        }
        Some(Rect::new(
            (self.logical_width - 112.0).max(12.0),
            (self.sheet_rect.y - 48.0).max(84.0),
            100.0,
            44.0,
        ))
    }
}
