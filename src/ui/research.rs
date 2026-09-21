//! Research and work-area panels.

use super::components::virtual_button;
use super::{UiAction, UiContext};
use crate::engine::{districts, progression};
use crate::state::{Technology, ZoneKind};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::Pointer;

pub(super) fn draw_research_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
) {
    let rect = Rect::new(238.0, 106.0, 680.0, 490.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.045, 0.055, 0.055, 0.98))
            .with_border(1.0, Color::new(0.58, 0.70, 0.62, 0.75)),
    );
    draw_text_block(
        "RESEARCH",
        rect.x + 24.0,
        rect.y + 20.0,
        160.0,
        22.0,
        18.0,
        0.0,
        dark::TEXT_BRIGHT,
    );
    draw_text_block(
        "Practical discoveries keep earlier commands intact.",
        rect.x + 24.0,
        rect.y + 50.0,
        420.0,
        20.0,
        14.0,
        0.0,
        dark::TEXT_DIM,
    );
    if let Some(current) = ctx.session.research.current {
        draw_text_block(
            &format!(
                "Studying {} · {:.0}%",
                current.label(),
                ctx.session.research.progress / current.duration(&ctx.data.config) * 100.0
            ),
            rect.x + 24.0,
            rect.y + 86.0,
            560.0,
            22.0,
            15.0,
            0.0,
            dark::ACCENT,
        );
        progress_bar(
            rect.x + 24.0,
            rect.y + 118.0,
            600.0,
            10.0,
            ctx.session.research.progress,
            current.duration(&ctx.data.config),
            dark::ACCENT,
        );
    }
    draw_research_choices(ctx, pointer, actions, rect);
}

fn draw_research_choices(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    rect: Rect,
) {
    let techs = visible_research_technologies(ctx);
    for (index, technology) in techs.into_iter().enumerate() {
        let y = rect.y + 154.0 + index as f32 * 70.0;
        let complete = ctx.session.research.is_unlocked(technology);
        let reachable = ctx.session.research.can_start(technology);
        let affordable = progression::can_afford_research(ctx.session, ctx.data, technology);
        let in_progress = ctx.session.research.current == Some(technology);
        draw_surface(
            Rect::new(rect.x + 24.0, y, 600.0, 56.0),
            &SurfaceStyle::new(if complete {
                Color::new(0.11, 0.22, 0.17, 1.0)
            } else {
                Color::new(0.075, 0.085, 0.085, 1.0)
            })
            .with_border(
                1.0,
                if complete {
                    dark::POSITIVE
                } else {
                    Color::new(0.40, 0.47, 0.43, 0.55)
                },
            ),
        );
        let research_text = ctx.data.text.research(technology.id());
        draw_text_block(
            research_text.map_or(technology.label(), |entry| entry.label.as_str()),
            rect.x + 40.0,
            y + 10.0,
            210.0,
            20.0,
            16.0,
            0.0,
            dark::TEXT_BRIGHT,
        );
        let cost = technology.cost(&ctx.data.config);
        let cost_text = if complete {
            "Discovered".to_owned()
        } else if in_progress {
            "In progress".to_owned()
        } else if !reachable {
            format!(
                "Need {} first",
                technology
                    .prerequisite()
                    .map_or("the previous discovery", Technology::label)
            )
        } else if affordable {
            format!("Cost · {}", cost.label())
        } else {
            missing_research_cost(ctx, cost)
        };
        draw_text_block(
            &cost_text,
            rect.x + 270.0,
            y + 11.0,
            190.0,
            18.0,
            11.0,
            0.0,
            if affordable {
                dark::ACCENT
            } else {
                dark::WARNING
            },
        );
        draw_text_block(
            research_text.map_or("", |entry| entry.description.as_str()),
            rect.x + 40.0,
            y + 32.0,
            390.0,
            18.0,
            12.0,
            0.0,
            dark::TEXT_DIM,
        );
        if complete {
            draw_text_block(
                "DISCOVERED",
                rect.x + 492.0,
                y + 19.0,
                110.0,
                18.0,
                11.0,
                0.0,
                dark::POSITIVE,
            );
        } else if in_progress {
            draw_text_block(
                "STUDYING",
                rect.x + 496.0,
                y + 19.0,
                104.0,
                18.0,
                11.0,
                0.0,
                dark::ACCENT,
            );
        } else if reachable
            && virtual_button(
                Rect::new(rect.x + 478.0, y + 6.0, 124.0, 44.0),
                "Study",
                affordable,
                ButtonTone::Secondary,
                pointer,
            )
        {
            actions.push(UiAction::StartResearch(technology));
        } else if !reachable {
            draw_text_block(
                "LOCKED",
                rect.x + 492.0,
                y + 19.0,
                110.0,
                18.0,
                11.0,
                0.0,
                dark::TEXT_DIM,
            );
        }
    }
    let toggle_y = if ctx.research_tree_expanded {
        rect.y + 384.0
    } else {
        rect.y + 244.0
    };
    if virtual_button(
        Rect::new(rect.x + 40.0, toggle_y, 190.0, 40.0),
        if ctx.research_tree_expanded {
            "Show next only"
        } else {
            "Show full tree"
        },
        true,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::ToggleResearchTree);
    }
    draw_text_block(
        "Binding Routines · study it at the completed Work Shed.",
        rect.x + 40.0,
        toggle_y + 48.0,
        rect.w - 80.0,
        20.0,
        12.0,
        0.0,
        dark::TEXT_DIM,
    );
}

pub(super) fn visible_research_technologies(ctx: &UiContext<'_>) -> Vec<Technology> {
    let all = [
        Technology::BindingRoutines,
        Technology::Gravecraft,
        Technology::OssuaryLogistics,
        Technology::DomainStewardship,
    ];
    if ctx.research_tree_expanded {
        return all[1..].to_vec();
    }
    let mut visible = Vec::new();
    for technology in all {
        if technology == Technology::BindingRoutines
            && ctx.session.research.current == Some(technology)
        {
            visible.push(technology);
            break;
        }
        if (technology != Technology::BindingRoutines
            && ctx.session.research.is_unlocked(technology))
            || ctx.session.research.current == Some(technology)
        {
            visible.push(technology);
        } else if ctx.session.research.can_start(technology)
            || (technology == Technology::Gravecraft
                && ctx.session.research.current == Some(Technology::BindingRoutines))
        {
            visible.push(technology);
            break;
        }
    }
    visible
}

fn missing_research_cost(ctx: &UiContext<'_>, cost: crate::data::ResearchCost) -> String {
    let mut missing = Vec::new();
    if ctx.session.economy.bones < cost.bones {
        missing.push(format!("B{} bones", cost.bones - ctx.session.economy.bones));
    }
    if ctx.session.economy.mana < cost.mana {
        missing.push(format!("M{} mana", cost.mana - ctx.session.economy.mana));
    }
    format!("Need {}", missing.join(" + "))
}
pub(super) fn draw_zones_panel(ctx: &UiContext<'_>, pointer: Pointer, actions: &mut Vec<UiAction>) {
    let domain_unlocked = ctx
        .session
        .research
        .is_unlocked(Technology::DomainStewardship);
    let rect = if domain_unlocked {
        Rect::new(350.0, 410.0, 580.0, 196.0)
    } else {
        Rect::new(350.0, 460.0, 580.0, 146.0)
    };
    if !ctx.session.research.is_unlocked(Technology::Gravecraft) {
        draw_small_info_panel(
            "WORK AREAS",
            "Study Gravecraft after Binding Routines to paint work areas across the clearing.",
        );
        return;
    }
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.055, 0.065, 0.065, 0.97))
            .with_border(1.0, Color::new(0.56, 0.67, 0.60, 0.70)),
    );
    draw_text_block(
        "WORK AREAS · tap a tool, then paint or clear tiles",
        rect.x + 18.0,
        rect.y + 14.0,
        440.0,
        16.0,
        12.0,
        0.0,
        dark::TEXT_DIM,
    );
    draw_zone_controls(ctx, pointer, actions, rect, domain_unlocked);
}

fn draw_zone_controls(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    rect: Rect,
    domain_unlocked: bool,
) {
    for (index, kind) in [ZoneKind::Work, ZoneKind::Storage, ZoneKind::Patrol]
        .into_iter()
        .enumerate()
    {
        let button = Rect::new(
            rect.x + 18.0 + index as f32 * 124.0,
            rect.y + 42.0,
            112.0,
            44.0,
        );
        if virtual_button(
            button,
            if ctx.zone_mode == Some(kind) {
                "Done"
            } else {
                kind.label()
            },
            true,
            if ctx.zone_mode == Some(kind) {
                ButtonTone::Positive
            } else {
                ButtonTone::Secondary
            },
            pointer,
        ) {
            actions.push(UiAction::ToggleZone(kind));
        }
    }
    if domain_unlocked {
        draw_zone_route_controls(ctx, pointer, actions, rect);
    } else {
        let message = if ctx
            .session
            .research
            .is_unlocked(Technology::OssuaryLogistics)
        {
            "Storage and Patrol use nearby marked posts; Work favors nearby gathering.".to_owned()
        } else {
            "Work and patrol markings are visible; Logistics will connect storage and production."
                .to_owned()
        };
        draw_text_block(
            &message,
            rect.x + 18.0,
            rect.y + 104.0,
            rect.w - 36.0,
            22.0,
            13.0,
            0.0,
            dark::TEXT_DIM,
        );
    }
}

fn draw_zone_route_controls(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    rect: Rect,
) {
    draw_text_block(
        "ROUTE POLICY · repeat workers",
        rect.x + 18.0,
        rect.y + 96.0,
        280.0,
        16.0,
        11.0,
        0.0,
        dark::TEXT_DIM,
    );
    let button_width = (rect.w - 52.0) / 3.0;
    for (index, kind) in [ZoneKind::Work, ZoneKind::Storage, ZoneKind::Patrol]
        .into_iter()
        .enumerate()
    {
        if virtual_button(
            Rect::new(
                rect.x + 18.0 + index as f32 * (button_width + 8.0),
                rect.y + 114.0,
                button_width,
                40.0,
            ),
            ctx.session.world.route_policies.for_kind(kind).label(),
            ctx.session.phase == crate::state::GamePhase::Playing,
            ButtonTone::Secondary,
            pointer,
        ) {
            actions.push(UiAction::CycleRoutePolicy(kind));
        }
    }
    let storage_hint = format!(
        "{} · +{} capacity/tile",
        districts::storage_summary(ctx.session, &ctx.data.config.district_rules),
        ctx.data.config.district_rules.storage_volume_per_tile
    );
    draw_text_block(
        &storage_hint,
        rect.x + 18.0,
        rect.y + 160.0,
        rect.w - 36.0,
        18.0,
        11.0,
        0.0,
        if districts::storage_space(ctx.session, &ctx.data.config.district_rules) == 0 {
            dark::WARNING
        } else {
            dark::ACCENT
        },
    );
    draw_text_block(
        "Direct orders keep their existing route behavior.",
        rect.x + 18.0,
        rect.y + 180.0,
        rect.w - 36.0,
        18.0,
        12.0,
        0.0,
        dark::TEXT_DIM,
    );
}

pub(super) fn draw_small_info_panel(title: &str, message: &str) {
    draw_surface(
        Rect::new(350.0, 500.0, 580.0, 100.0),
        &SurfaceStyle::new(Color::new(0.055, 0.065, 0.065, 0.97))
            .with_border(1.0, Color::new(0.56, 0.67, 0.60, 0.70)),
    );
    draw_text_block(title, 370.0, 518.0, 200.0, 18.0, 12.0, 0.0, dark::TEXT_DIM);
    draw_text_block(message, 370.0, 548.0, 540.0, 36.0, 14.0, 4.0, dark::TEXT);
}
