//! Supply comparisons, optional item lore, and field-repair access.

use super::{CodexAction, CodexScreen};
use crate::data::{item::ConsumableEffect, GameData};
use crate::state::GameSession;
use crate::ui::menu_button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn draw(
    screen: &mut CodexScreen,
    data: &GameData,
    session: &GameSession,
    content: Rect,
    mouse: Vec2,
    actions: &mut Vec<CodexAction>,
) {
    let inventory = &session.profile.inventory;
    draw_ui_text_ex(
        "Consumables — potions and ammo are used in combat; field kits on the road.",
        content.x,
        content.y + 6.0,
        TextStyle::new(15.0, dark::TEXT_DIM).params(),
    );
    let view = Rect::new(content.x, content.y + 28.0, content.w, content.h - 96.0);
    let height = inventory.consumables.len() as f32 * 64.0;
    screen.item_scroll.update_at(view, height, mouse);
    let action_mouse = if screen.item_scroll.absorbs_press() {
        vec2(-10000.0, -10000.0)
    } else {
        mouse
    };
    if inventory.consumables.is_empty() {
        draw_ui_text_ex(
            "The bag is empty. Buy supplies at a settlement post.",
            view.x,
            view.y + 26.0,
            TextStyle::new(16.0, dark::TEXT_DIM).params(),
        );
    }
    for (index, (id, count)) in inventory.consumables.iter().enumerate() {
        let Some(item) = data.items.get(id) else {
            continue;
        };
        let row = Rect::new(
            view.x,
            view.y + index as f32 * 64.0 - screen.item_scroll.offset(),
            view.w - 20.0,
            60.0,
        );
        if !is_fully_visible(row, view) {
            continue;
        }
        draw_ui_text_ex(
            &format!("{} ×{}  [{}]", item.name, count, item.category()),
            row.x,
            row.y + 22.0,
            TextStyle::new(17.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &effect_summary(item.effect),
            row.x,
            row.y + 46.0,
            TextStyle::new(15.0, dark::TEXT_DIM).params(),
        );
        if menu_button(
            Rect::new(row.right() - 132.0, row.y + 8.0, 124.0, 44.0),
            "Details",
            true,
            action_mouse,
        ) {
            actions.push(CodexAction::InspectItem(id.clone()));
        }
    }
    screen.item_scroll.draw_scrollbar(view, height);

    let damaged = inventory
        .items
        .iter()
        .filter(|item| !item.is_usable())
        .count();
    let kits = inventory.consumable_count("repair_kit");
    let repair = Rect::new(content.x, content.bottom() - 48.0, 600.0, 44.0);
    if kits > 0 && damaged > 0 {
        if menu_button(
            repair,
            &format!("Use 1 Repair Kit — mend a damaged graft ({} hurt)", damaged),
            true,
            mouse,
        ) {
            actions.push(CodexAction::FieldRepair);
        }
    } else {
        let note = if damaged == 0 {
            "No damaged graftware."
        } else {
            "No repair kits in the bag."
        };
        draw_ui_text_ex(
            note,
            repair.x,
            repair.y + 28.0,
            TextStyle::new(15.0, dark::TEXT_DIM).params(),
        );
    }
}

fn effect_summary(effect: ConsumableEffect) -> String {
    match effect {
        ConsumableEffect::MendLimb { amount } => format!(
            "Mend a wounded limb: {:.0} HP; otherwise {:.1} core HP",
            amount,
            amount * 0.5
        ),
        ConsumableEffect::RestoreVigor { amount } => format!("Restore {:.0} vigor", amount),
        ConsumableEffect::VentStrain { amount } => format!("Vent {:.0} strain", amount),
        ConsumableEffect::ShieldCore { amount } => {
            format!("Add {:.0} core shield, up to shield capacity", amount)
        }
        ConsumableEffect::FieldRepair => "Spend 1 kit to repair 1 damaged graft".to_owned(),
        ConsumableEffect::Ammo {
            magazine,
            damage_mult,
            burn_dps,
            burn_secs,
        } => {
            let mut summary = format!("{} shots · {:.0}% damage", magazine, damage_mult * 100.0);
            if burn_dps > 0.0 && burn_secs > 0.0 {
                summary.push_str(&format!(" · burn {:.0}/s for {:.0}s", burn_dps, burn_secs));
            }
            summary
        }
    }
}
