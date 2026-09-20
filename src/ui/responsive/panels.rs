//! Management panels presented inside the compact command sheet.

use super::super::components::{compact_virtual_button, virtual_button};
use super::super::market::draw_compact_market_panel;
use super::super::{DomainOverlay, Panel, UiAction, UiContext};
use crate::engine::{alerts, districts, progression};
use crate::state::{BuildingKind, GamePhase, Selection, Technology, UndeadKind, ZoneKind};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::Pointer;

mod domain;
mod zones;

pub(super) fn draw_compact_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    match ctx.panel {
        Panel::Build => draw_compact_build_panel(ctx, pointer, actions, sheet),
        Panel::Orders => draw_compact_orders_panel(ctx, pointer, actions, sheet),
        Panel::Undead => draw_compact_undead_panel(ctx, pointer, actions, sheet),
        Panel::Research => draw_compact_research_panel(ctx, pointer, actions, sheet),
        Panel::Zones => zones::draw_compact_zones_panel(ctx, pointer, actions, sheet),
        Panel::Domain => domain::draw_compact_domain_panel(ctx, pointer, actions, sheet),
        Panel::Feed => draw_compact_feed_panel(ctx, pointer, actions, sheet),
        Panel::Market => draw_compact_market_panel(ctx, pointer, actions, sheet),
        Panel::More => draw_compact_more_panel(ctx, pointer, actions, sheet),
        Panel::None => {}
    }
}

fn draw_compact_more_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("MORE TOOLS", sheet);
    draw_text_block(
        "Open secondary tools only when the cemetery needs them.",
        sheet.x + 16.0,
        sheet.y + 112.0,
        sheet.w - 32.0,
        28.0,
        13.0,
        3.0,
        dark::TEXT_DIM,
    );
    let entries = [
        (Panel::Undead, "Undead", true),
        (
            Panel::Zones,
            "Zones",
            ctx.session.research.is_unlocked(Technology::Gravecraft),
        ),
        (
            Panel::Domain,
            "Domain",
            ctx.session
                .research
                .is_unlocked(Technology::DomainStewardship),
        ),
        (Panel::Feed, "History / Notes", true),
    ];
    for (index, (panel, label, enabled)) in entries.into_iter().enumerate() {
        let button = Rect::new(
            sheet.x + 16.0,
            sheet.y + 148.0 + index as f32 * 50.0,
            sheet.w - 32.0,
            44.0,
        );
        if compact_virtual_button(button, label, enabled, ButtonTone::Secondary, 13.0, pointer) {
            actions.push(UiAction::TogglePanel(panel));
        }
    }
    draw_text_block(
        "Help · select an actor, use its visible action, and tap Done or Cancel to leave a mode.",
        sheet.x + 16.0,
        sheet.y + 356.0,
        sheet.w - 32.0,
        28.0,
        11.0,
        3.0,
        dark::ACCENT,
    );
}

fn compact_panel_title(title: &str, sheet: Rect) {
    draw_text_block(
        title,
        sheet.x + 16.0,
        sheet.y + 84.0,
        sheet.w - 32.0,
        22.0,
        16.0,
        0.0,
        dark::TEXT_BRIGHT,
    );
}

fn draw_compact_build_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("BUILD PALETTE", sheet);
    let e = &ctx.session.economy;
    let half = (sheet.w - 42.0) / 2.0;
    for (index, kind) in [
        BuildingKind::WorkShed,
        BuildingKind::GraveLantern,
        BuildingKind::OssuaryKiln,
    ]
    .into_iter()
    .enumerate()
    {
        let Some(def) = ctx.data.buildings.get(kind.id()) else {
            continue;
        };
        let cost = if def.mana_cost > 0 {
            format!("B{} M{} W{}", def.bones_cost, def.mana_cost, def.wood_cost)
        } else {
            format!("B{} W{}", def.bones_cost, def.wood_cost)
        };
        let label = if sheet.w < 500.0 {
            let short_name = match kind {
                BuildingKind::WorkShed => "Shed",
                BuildingKind::GraveLantern => "Lantern",
                BuildingKind::OssuaryKiln => "Kiln",
            };
            format!("{} · {cost}", short_name)
        } else {
            format!("{} · {cost}", def.name)
        };
        let unlocked = kind != BuildingKind::OssuaryKiln
            || ctx
                .session
                .research
                .is_unlocked(Technology::OssuaryLogistics);
        let button = Rect::new(
            sheet.x + 16.0 + (index % 2) as f32 * (half + 10.0),
            sheet.y + 116.0 + (index / 2) as f32 * 52.0,
            half,
            44.0,
        );
        if virtual_button(
            button,
            &label,
            unlocked
                && ctx.session.phase == GamePhase::Playing
                && !ctx.session.has_building(kind)
                && !ctx.session.building_in_progress(kind)
                && e.bones >= def.bones_cost
                && e.mana >= def.mana_cost
                && e.wood >= def.wood_cost,
            ButtonTone::Primary,
            pointer,
        ) {
            actions.push(UiAction::BeginPlacement(kind));
        }
    }
    let cost =
        crate::state::next_plot_unlock_cost(&ctx.data.config, ctx.session.progress.unlocked_plots);
    if virtual_button(
        Rect::new(sheet.x + 16.0, sheet.y + 222.0, sheet.w - 32.0, 44.0),
        &format!("Open next grave · {} wood", cost),
        ctx.session.progress.unlocked_plots < ctx.data.config.victory_plots
            && e.wood >= cost
            && ctx.session.phase == GamePhase::Playing,
        ButtonTone::Positive,
        pointer,
    ) {
        actions.push(UiAction::UnlockPlot);
    }
    if let Some(lantern) = ctx.data.buildings.get(BuildingKind::GraveLantern.id()) {
        let mut blockers = Vec::new();
        if e.bones < lantern.bones_cost {
            blockers.push(format!("bones {}", lantern.bones_cost - e.bones));
        }
        if e.mana < lantern.mana_cost {
            blockers.push(format!("mana {}", lantern.mana_cost - e.mana));
        }
        if e.wood < lantern.wood_cost {
            blockers.push(format!("wood {}", lantern.wood_cost - e.wood));
        }
        if !blockers.is_empty() {
            draw_text_block(
                &format!("Lantern unavailable · need {}", blockers.join(", ")),
                sheet.x + 16.0,
                sheet.y + 270.0,
                sheet.w - 32.0,
                16.0,
                10.0,
                0.0,
                dark::WARNING,
            );
        }
    }
}

fn draw_compact_orders_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("WORKER ORDERS", sheet);
    for (index, job) in ctx.session.workforce.priorities.iter().copied().enumerate() {
        let y = sheet.y + 110.0 + index as f32 * 44.0;
        draw_text_block(
            &format!("{}. {}", index + 1, job.label()),
            sheet.x + 16.0,
            y + 13.0,
            sheet.w - 150.0,
            18.0,
            13.0,
            0.0,
            dark::TEXT_BRIGHT,
        );
        let up = Rect::new(sheet.right() - 126.0, y, 56.0, 40.0);
        let down = Rect::new(sheet.right() - 64.0, y, 56.0, 40.0);
        if compact_virtual_button(
            up,
            "Up",
            index > 0 && ctx.session.phase == GamePhase::Playing,
            ButtonTone::Secondary,
            11.0,
            pointer,
        ) {
            actions.push(UiAction::MovePriority(job, -1));
        }
        if compact_virtual_button(
            down,
            "Down",
            index + 1 < ctx.session.workforce.priorities.len()
                && ctx.session.phase == GamePhase::Playing,
            ButtonTone::Secondary,
            10.0,
            pointer,
        ) {
            actions.push(UiAction::MovePriority(job, 1));
        }
    }
}

fn draw_compact_undead_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("UNDEAD", sheet);
    let skeleton = ctx
        .data
        .undead
        .get(UndeadKind::Skeleton.id())
        .expect("validated skeleton");
    let brute = ctx
        .data
        .undead
        .get(UndeadKind::BruteSkeleton.id())
        .expect("validated brute");
    let half = (sheet.w - 42.0) / 2.0;
    if virtual_button(
        Rect::new(sheet.x + 16.0, sheet.y + 122.0, half, 52.0),
        &format!(
            "Skeleton · B{} M{}",
            skeleton.bones_cost, skeleton.mana_cost
        ),
        ctx.session.economy.bones >= skeleton.bones_cost
            && ctx.session.economy.mana >= skeleton.mana_cost
            && ctx.session.phase == GamePhase::Playing,
        ButtonTone::Primary,
        pointer,
    ) {
        actions.push(UiAction::Raise(UndeadKind::Skeleton));
    }
    if virtual_button(
        Rect::new(sheet.x + 26.0 + half, sheet.y + 122.0, half, 52.0),
        &format!("Brute · B{} M{}", brute.bones_cost, brute.mana_cost),
        ctx.session.economy.bones >= brute.bones_cost
            && ctx.session.economy.mana >= brute.mana_cost
            && ctx.session.phase == GamePhase::Playing
            && ctx
                .session
                .economy
                .corpses
                .iter()
                .any(|corpse| corpse.quality == crate::state::CorpseQuality::Notable),
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::Raise(UndeadKind::BruteSkeleton));
    }
    let has_notable = ctx
        .session
        .economy
        .corpses
        .iter()
        .any(|corpse| corpse.quality == crate::state::CorpseQuality::Notable);
    let mut brute_blockers = Vec::new();
    if !has_notable {
        brute_blockers.push("a Notable corpse".to_owned());
    }
    if ctx.session.economy.bones < brute.bones_cost {
        brute_blockers.push(format!(
            "B{} bones",
            brute.bones_cost - ctx.session.economy.bones
        ));
    }
    if ctx.session.economy.mana < brute.mana_cost {
        brute_blockers.push(format!(
            "M{} mana",
            brute.mana_cost - ctx.session.economy.mana
        ));
    }
    if !brute_blockers.is_empty() {
        draw_text_block(
            &format!("Brute unavailable · need {}.", brute_blockers.join(", ")),
            sheet.x + 16.0,
            sheet.y + 184.0,
            sheet.w - 32.0,
            18.0,
            11.0,
            0.0,
            dark::TEXT_DIM,
        );
    }
}

fn draw_compact_research_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("RESEARCH", sheet);
    let techs = [
        Technology::Gravecraft,
        Technology::OssuaryLogistics,
        Technology::DomainStewardship,
    ];
    for (index, technology) in techs.into_iter().enumerate() {
        let y = sheet.y + 110.0 + index as f32 * 54.0;
        let complete = ctx.session.research.is_unlocked(technology);
        let affordable = progression::can_afford_research(ctx.session, ctx.data, technology);
        draw_text_block(
            technology.label(),
            sheet.x + 16.0,
            y + 7.0,
            sheet.w - 124.0,
            18.0,
            13.0,
            0.0,
            dark::TEXT_BRIGHT,
        );
        let cost = technology.cost(&ctx.data.config);
        let cost_text = if affordable {
            format!("Cost · {}", cost.label())
        } else {
            let mut missing = Vec::new();
            if ctx.session.economy.bones < cost.bones {
                missing.push(format!("B{} bones", cost.bones - ctx.session.economy.bones));
            }
            if ctx.session.economy.mana < cost.mana {
                missing.push(format!("M{} mana", cost.mana - ctx.session.economy.mana));
            }
            format!("Need {}", missing.join(" + "))
        };
        draw_text_block(
            &cost_text,
            sheet.x + 16.0,
            y + 43.0,
            sheet.w - 124.0,
            14.0,
            9.0,
            0.0,
            if affordable {
                dark::ACCENT
            } else {
                dark::WARNING
            },
        );
        draw_text_block(
            ctx.data
                .text
                .research(technology.id())
                .map_or("", |entry| entry.description.as_str()),
            sheet.x + 16.0,
            y + 25.0,
            sheet.w - 124.0,
            14.0,
            10.0,
            0.0,
            dark::TEXT_DIM,
        );
        if compact_virtual_button(
            Rect::new(sheet.right() - 96.0, y, 80.0, 44.0),
            if complete {
                "Done"
            } else if ctx.session.research.current == Some(technology) {
                "Studying"
            } else {
                "Study"
            },
            !complete
                && ctx.session.research.can_start(technology)
                && affordable
                && ctx.session.phase == GamePhase::Playing,
            if complete {
                ButtonTone::Secondary
            } else {
                ButtonTone::Positive
            },
            10.0,
            pointer,
        ) {
            actions.push(UiAction::StartResearch(technology));
        }
    }
    draw_text_block(
        "Binding Routines is studied at the Work Shed.",
        sheet.x + 16.0,
        sheet.y + 278.0,
        sheet.w - 32.0,
        18.0,
        10.0,
        0.0,
        dark::TEXT_DIM,
    );
}

pub(super) fn compact_advisory_label(title: &str) -> &'static str {
    match title {
        "Patrol coverage" => "Staff patrol",
        "Work district idle" => "Assign work",
        "Storage district idle" => "Staff storage",
        "District route gap" => "Clear district route",
        "Route policy waiting" => "Inspect worker",
        _ => "Inspect route",
    }
}

pub(super) fn compact_advisory_action(ctx: &UiContext<'_>, target: Selection) -> UiAction {
    match target {
        Selection::Worker(index) => UiAction::SelectWorker(index),
        Selection::Ground(tile) => UiAction::SelectTile(tile),
        Selection::Grave(index) => ctx.session.world.plots.get(index).map_or(
            UiAction::SelectTile(ctx.session.world.stockpile_position()),
            |plot| UiAction::SelectTile(plot.position),
        ),
        Selection::Necromancer => UiAction::SelectNecromancer,
        Selection::Building(index) => ctx.session.world.buildings.get(index).map_or(
            UiAction::SelectTile(ctx.session.world.stockpile_position()),
            |building| UiAction::SelectTile(building.position),
        ),
    }
}

fn draw_compact_feed_panel(
    ctx: &UiContext<'_>,
    pointer: Pointer,
    actions: &mut Vec<UiAction>,
    sheet: Rect,
) {
    compact_panel_title("FIELD NOTES", sheet);
    let kiln = &ctx.session.progress.production_ledger;
    let kiln_summary = format!(
        "Kiln {}c · W+{} · S-{:.0}",
        kiln.total_cycles, kiln.wards_sealed, kiln.suspicion_quieted
    );
    let ledger = if sheet.w >= 520.0 {
        format!(
            "{} · {}",
            districts::ledger_summary(ctx.session),
            kiln_summary
        )
    } else {
        let ledger = &ctx.session.progress.district_ledger;
        format!(
            "Ledger W{} · S+{} · P-{:.1} · {}",
            ledger.work_cycles, ledger.storage_bonus_items, ledger.patrol_quieting, kiln_summary
        )
    };
    draw_text_block(
        &ledger,
        sheet.x + 16.0,
        sheet.y + 104.0,
        sheet.w - 128.0,
        16.0,
        11.0,
        0.0,
        dark::ACCENT,
    );
    let show_activity = !ctx
        .session
        .progress
        .district_ledger
        .recent_activity
        .is_empty();
    if show_activity {
        draw_text_block(
            &districts::latest_activity_summary(ctx.session),
            sheet.x + 16.0,
            sheet.y + 120.0,
            sheet.w - 32.0,
            16.0,
            11.0,
            0.0,
            dark::TEXT_DIM,
        );
    }
    if virtual_button(
        Rect::new(sheet.right() - 92.0, sheet.y + 80.0, 76.0, 40.0),
        "Close",
        true,
        ButtonTone::Secondary,
        pointer,
    ) {
        actions.push(UiAction::TogglePanel(Panel::None));
    }
    let page_size = 3;
    let page_count = ctx
        .session
        .pressure
        .feed
        .len()
        .saturating_sub(1)
        / page_size
        + 1;
    let page = ctx.feed_page.min(page_count.saturating_sub(1));
    for (index, entry) in ctx
        .session
        .pressure
        .feed
        .iter()
        .skip(page * page_size)
        .take(page_size)
        .enumerate()
    {
        let y = sheet.y + if show_activity { 148.0 } else { 132.0 } + index as f32 * 52.0;
        draw_text_block(
            &entry.message,
            sheet.x + 16.0,
            y,
            sheet.w - 32.0,
            42.0,
            12.0,
            3.0,
            if index == 0 {
                dark::TEXT_BRIGHT
            } else {
                dark::TEXT_DIM
            },
        );
    }
    if page_count > 1 {
        let y = sheet.y + 332.0;
        if compact_virtual_button(
            Rect::new(sheet.x + 16.0, y, 94.0, 44.0),
            "Earlier",
            page > 0,
            ButtonTone::Secondary,
            11.0,
            pointer,
        ) {
            actions.push(UiAction::PageFeed(-1));
        }
        draw_text_centered_in_box(
            &format!("Page {} / {}", page + 1, page_count),
            sheet.x + 118.0,
            y,
            sheet.w - 236.0,
            44.0,
            11.0,
            dark::TEXT_DIM,
        );
        if compact_virtual_button(
            Rect::new(sheet.right() - 110.0, y, 94.0, 44.0),
            "Later",
            page + 1 < page_count,
            ButtonTone::Secondary,
            11.0,
            pointer,
        ) {
            actions.push(UiAction::PageFeed(1));
        }
    }
}
