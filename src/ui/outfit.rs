//! Camp screen: party management and graftware outfitting, with the live
//! Power Capacity readout from `creature.md` §5. Becomes the settlement
//! outfitting bench once the settlement layer lands.

use crate::data::GameData;
use crate::model::creature::CreatureInstance;
use crate::state::GameSession;
use crate::ui::creature_art;
use crate::ui::{
    element_color, logical_mouse_released, menu_button, LOGICAL_HEIGHT, LOGICAL_WIDTH,
};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{draw_ui_text_ex, RectExt, VirtualUi};

mod help;

const HELP_BUTTON: Rect = Rect::new(1022.0, 18.0, 100.0, 44.0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutfitAction {
    SelectCreature(u64),
    SelectSlot {
        limb_id: String,
        slot: usize,
    },
    Unequip {
        creature: u64,
        limb_id: String,
        slot: usize,
    },
    Equip {
        creature: u64,
        limb_id: String,
        slot: usize,
        item: u64,
    },
    Repair(u64),
    ToParty(u64),
    ToStorage(u64),
    Back,
}

#[derive(Debug, Default)]
pub struct OutfitScreen {
    pub selected: Option<u64>,
    pub selected_slot: Option<(String, usize)>,
    pub(crate) roster_scroll: ScrollArea,
    pub(crate) item_scroll: ScrollArea,
    pub(crate) help_open: bool,
}

struct RosterRowContext<'a> {
    data: &'a GameData,
    mouse: Vec2,
    action_mouse: Vec2,
    accepts_press: bool,
    actions: &'a mut Vec<OutfitAction>,
    content: Rect,
    slots_free: u32,
    selected: Option<u64>,
}

struct MountInteraction<'a> {
    mouse: Vec2,
    actions: &'a mut Vec<OutfitAction>,
}

impl OutfitScreen {
    /// Capture hook for the persistent, reopenable bench guide.
    pub fn force_help_capture(&mut self) {
        self.help_open = true;
    }

    pub fn draw(
        &mut self,
        data: &GameData,
        session: &GameSession,
        ui: &VirtualUi,
    ) -> Vec<OutfitAction> {
        let mut actions = Vec::new();
        let mouse = ui.mouse_position();
        let was_help_open = self.help_open;
        let mut help_input_consumed = false;

        if self.help_open {
            if is_key_pressed(KeyCode::Escape) || logical_mouse_released(HELP_BUTTON) {
                self.help_open = false;
                help_input_consumed = true;
            }
        } else if logical_mouse_released(HELP_BUTTON) {
            self.help_open = true;
            help_input_consumed = true;
        }

        if is_key_pressed(KeyCode::Escape) && !was_help_open && !help_input_consumed {
            actions.push(OutfitAction::Back);
        }

        self.draw_header(session, mouse, &mut actions);
        self.draw_roster(data, session, mouse, &mut actions);
        self.draw_creature_panel(data, session, mouse, &mut actions);
        self.draw_item_panel(data, session, mouse, &mut actions);
        if self.help_open {
            self.draw_help();
        }
        if was_help_open || help_input_consumed {
            actions.clear();
        }
        actions
    }

    fn draw_header(&self, session: &GameSession, mouse: Vec2, actions: &mut Vec<OutfitAction>) {
        let rect = Rect::new(18.0, 14.0, LOGICAL_WIDTH - 36.0, 52.0);
        draw_surface(
            rect,
            &SurfaceStyle::new(Color::new(0.08, 0.09, 0.12, 0.96))
                .with_border(1.0, Color::new(0.38, 0.45, 0.58, 0.65)),
        );
        draw_ui_text_ex(
            "CAMP — party & grafting",
            rect.x + 16.0,
            rect.y + 33.0,
            TextStyle::new(24.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            &format!("scrip {}", session.profile.inventory.scrip),
            rect.right() - 300.0,
            rect.y + 33.0,
            TextStyle::new(18.0, dark::TEXT).params(),
        );
        if menu_button(
            Rect::new(rect.right() - 130.0, rect.y + 4.0, 116.0, 44.0),
            "Back [Esc]",
            true,
            mouse,
        ) {
            actions.push(OutfitAction::Back);
        }
        menu_button(
            Rect::new(rect.right() - 240.0, rect.y + 4.0, 100.0, 44.0),
            "HELP",
            true,
            mouse,
        );
    }

    fn draw_roster(
        &mut self,
        data: &GameData,
        session: &GameSession,
        mouse: Vec2,
        actions: &mut Vec<OutfitAction>,
    ) {
        let roster = &session.profile.roster;
        let rect = Rect::new(18.0, 80.0, 320.0, LOGICAL_HEIGHT - 98.0);
        let style = panel_style();
        draw_surface_with_title(
            rect,
            Some(&format!(
                "Roster — party {}/{}",
                roster.slots_used(data),
                data.balance.party_slot_budget
            )),
            &style,
            TextStyle::new(16.0, dark::TEXT),
        );
        let content = rect.inset(12.0);
        let base_view = Rect::new(content.x, content.y + 30.0, content.w, content.h - 30.0);
        let view = base_view;
        let stored_count = roster.stored().count();
        let total_height =
            40.0 + roster.party.len() as f32 * 52.0 + 34.0 + stored_count as f32 * 52.0;
        self.roster_scroll.update_at(view, total_height, mouse);
        let mut y = view.y + 10.0 - self.roster_scroll.offset();

        let slots_free = roster.slots_free(data);
        let accepts_press = !self.roster_scroll.absorbs_press();
        let mut row_context = RosterRowContext {
            data,
            mouse,
            action_mouse: if accepts_press {
                mouse
            } else {
                vec2(-10000.0, -10000.0)
            },
            accepts_press,
            actions,
            content,
            slots_free,
            selected: self.selected,
        };
        for creature in roster.party_members() {
            if y + 46.0 >= view.y && y <= view.bottom() {
                y = self.roster_row(&mut row_context, y, creature, true);
            } else {
                y += 52.0;
            }
        }
        y += 10.0;
        draw_ui_text_ex(
            "— settlement storage —",
            content.x + 4.0,
            y,
            TextStyle::new(14.0, dark::TEXT_DIM).params(),
        );
        y += 14.0;
        let mut any_stored = false;
        let stored: Vec<_> = roster.stored().collect();
        for creature in stored {
            any_stored = true;
            if y + 46.0 >= view.y && y <= view.bottom() {
                y = self.roster_row(&mut row_context, y, creature, false);
            } else {
                y += 52.0;
            }
        }
        if !any_stored {
            draw_ui_text_ex(
                "(empty)",
                content.x + 4.0,
                y + 16.0,
                TextStyle::new(14.0, dark::TEXT_DIM).params(),
            );
        }
        self.roster_scroll.draw_scrollbar(view, total_height);
    }

    fn roster_row(
        &self,
        ctx: &mut RosterRowContext<'_>,
        y: f32,
        creature: &crate::model::creature::CreatureInstance,
        in_party: bool,
    ) -> f32 {
        let species = creature.species(ctx.data);
        let row = Rect::new(ctx.content.x, y, ctx.content.w, 46.0);
        let selected = ctx.selected == Some(creature.id);
        let hovered = row.contains_point(ctx.mouse);
        let fill = if selected {
            Color::new(0.18, 0.24, 0.32, 1.0)
        } else if hovered {
            Color::new(0.14, 0.17, 0.22, 1.0)
        } else {
            Color::new(0.10, 0.115, 0.15, 1.0)
        };
        draw_surface(row, &SurfaceStyle::new(fill));
        draw_circle(
            row.x + 16.0,
            row.y + 23.0,
            8.0,
            element_color(species.element),
        );
        draw_ui_text_ex(
            &format!(
                "{} ({})",
                creature.display_name(ctx.data),
                species.size.slot_cost(&ctx.data.balance)
            ),
            row.x + 32.0,
            row.y + 20.0,
            TextStyle::new(16.0, dark::TEXT).params(),
        );
        draw_ui_text_ex(
            &format!(
                "{} · {} mounts · bond {:.1}",
                species.size.display_name(),
                species.mount_count(),
                creature.bond
            ),
            row.x + 32.0,
            row.y + 38.0,
            TextStyle::new(12.0, dark::TEXT_DIM).params(),
        );
        if ctx.accepts_press && hovered && is_mouse_button_released(MouseButton::Left) {
            ctx.actions.push(OutfitAction::SelectCreature(creature.id));
        }
        let btn = Rect::new(row.right() - 62.0, row.y + 8.0, 56.0, 30.0);
        if in_party {
            if menu_button(btn, "Store", true, ctx.action_mouse) {
                ctx.actions.push(OutfitAction::ToStorage(creature.id));
            }
        } else {
            let fits = species.size.slot_cost(&ctx.data.balance) <= ctx.slots_free;
            if menu_button(btn, "Take", fits, ctx.action_mouse) {
                ctx.actions.push(OutfitAction::ToParty(creature.id));
            }
        }
        y + 52.0
    }

    fn draw_creature_panel(
        &self,
        data: &GameData,
        session: &GameSession,
        mouse: Vec2,
        actions: &mut Vec<OutfitAction>,
    ) {
        let rect = Rect::new(350.0, 80.0, 470.0, LOGICAL_HEIGHT - 98.0);
        let style = panel_style();
        let Some(creature) = self
            .selected
            .and_then(|id| session.profile.roster.creature(id))
        else {
            draw_surface_with_title(
                rect,
                Some("War-Body"),
                &style,
                TextStyle::new(16.0, dark::TEXT),
            );
            draw_ui_text_ex(
                "Select a creature to outfit.",
                rect.x + 20.0,
                rect.y + 70.0,
                TextStyle::new(16.0, dark::TEXT_DIM).params(),
            );
            return;
        };
        draw_surface_with_title(
            rect,
            Some(&format!("War-Body — {}", creature.display_name(data))),
            &style,
            TextStyle::new(16.0, dark::TEXT),
        );
        let content = rect.inset(16.0);

        // Live war-body portrait: reflects the current loadout, so equipping and
        // unequipping is the before/after of grafting in real time.
        self.draw_portrait(data, session, creature, content);

        let y = self.draw_summary(data, session, creature, content);
        let mut interaction = MountInteraction { mouse, actions };
        let y = self.draw_mounts(data, session, creature, content, y, &mut interaction);
        self.draw_boosts(data, session, creature, content, y);
        self.draw_rider_progress(content);
    }

    fn draw_summary(
        &self,
        data: &GameData,
        session: &GameSession,
        creature: &CreatureInstance,
        content: Rect,
    ) -> f32 {
        let species = creature.species(data);
        let mut y = content.y + 42.0;
        draw_ui_text_ex(
            &format!(
                "{} · {} · {} · {}",
                species.element.display_name(),
                species.size.display_name(),
                species.temperament.display_name(),
                species.archetype.display_name(),
            ),
            content.x,
            y,
            TextStyle::new(15.0, dark::TEXT).params(),
        );
        y += 22.0;
        draw_ui_text_ex(
            &format!("Power {} · Speed {}", species.power, species.speed),
            content.x,
            y,
            TextStyle::new(15.0, dark::TEXT_DIM).params(),
        );
        y += 20.0;
        draw_ui_text_ex(
            &format!(
                "{} chassis — {} graftware runs stronger here",
                species.element.display_name(),
                species.element.display_name()
            ),
            content.x,
            y,
            TextStyle::new(13.0, element_color(species.element)).params(),
        );
        y += 24.0;
        let capacity = species.derived(&data.balance).power_capacity;
        let draw_total = creature.total_power_draw(data, &session.profile.inventory);
        let over = creature.overdraw(data, &session.profile.inventory);
        let bar = Rect::new(content.x, y, content.w - 168.0, 20.0);
        draw_rectangle(
            bar.x,
            bar.y,
            bar.w,
            bar.h,
            Color::new(0.10, 0.11, 0.14, 1.0),
        );
        draw_rectangle(
            bar.x,
            bar.y,
            bar.w * (draw_total / capacity).min(1.0),
            bar.h,
            if over > 0.0 {
                Color::new(0.85, 0.35, 0.25, 1.0)
            } else {
                Color::new(0.4, 0.65, 0.45, 1.0)
            },
        );
        draw_ui_text_ex(
            &format!(
                "Power Draw {:.0} / {:.0}{}",
                draw_total,
                capacity,
                if over > 0.0 {
                    format!("  OVERDRAWN +{:.0} — strain will climb", over)
                } else {
                    String::new()
                }
            ),
            bar.x + 8.0,
            bar.y + 15.0,
            TextStyle::new(13.0, dark::TEXT_BRIGHT).params(),
        );
        (y + 34.0).max(content.y + 196.0)
    }

    fn draw_mounts(
        &self,
        data: &GameData,
        session: &GameSession,
        creature: &CreatureInstance,
        content: Rect,
        mut y: f32,
        interaction: &mut MountInteraction<'_>,
    ) -> f32 {
        for limb in &creature.species(data).limbs {
            draw_ui_text_ex(
                &format!("{}  ({})", limb.name, limb.region.display_name()),
                content.x,
                y + 14.0,
                TextStyle::new(14.0, dark::TEXT).params(),
            );
            let mut x = content.x + 190.0;
            if limb.mounts.is_empty() {
                draw_ui_text_ex(
                    "no mounts",
                    x,
                    y + 14.0,
                    TextStyle::new(13.0, dark::TEXT_DIM).params(),
                );
            }
            for (slot, class) in limb.mounts.iter().enumerate() {
                let btn = Rect::new(x, y - 8.0, 122.0, 42.0);
                let assigned = creature.assignment_at(&limb.id, slot);
                let selected = self.selected_slot.as_deref_pair() == Some((limb.id.as_str(), slot));
                let label = assigned
                    .and_then(|a| session.profile.inventory.item(a.item_id))
                    .and_then(|i| data.graftware.get(&i.def_id))
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| format!("[{}]", class.display_name()));
                let fill = if selected {
                    Color::new(0.25, 0.35, 0.30, 1.0)
                } else if assigned.is_some() {
                    Color::new(0.16, 0.19, 0.24, 1.0)
                } else {
                    Color::new(0.11, 0.13, 0.16, 1.0)
                };
                let hovered = btn.contains_point(interaction.mouse);
                draw_surface(
                    btn,
                    &SurfaceStyle::new(if hovered {
                        Color::new(fill.r + 0.05, fill.g + 0.05, fill.b + 0.05, 1.0)
                    } else {
                        fill
                    })
                    .with_border(1.0, Color::new(0.4, 0.45, 0.55, 0.5)),
                );
                draw_text_centered_in_box_ex(
                    &label,
                    btn.x + 4.0,
                    btn.y,
                    btn.w - 8.0,
                    btn.h,
                    TextStyle::new(12.0, dark::TEXT),
                );
                if hovered && is_mouse_button_released(MouseButton::Left) {
                    // Selecting an occupied slot only inspects it. Removal is
                    // an explicit action in the store panel, which protects a
                    // loadout from an accidental touch.
                    interaction.actions.push(OutfitAction::SelectSlot {
                        limb_id: limb.id.clone(),
                        slot,
                    });
                }
                x += 130.0;
            }
            y += 46.0;
        }
        draw_ui_text_ex(
            "Tap a slot to inspect it; REMOVE or choose a replacement explicitly",
            content.x,
            y + 16.0,
            TextStyle::new(13.0, dark::TEXT_DIM).params(),
        );
        y + 38.0
    }

    fn draw_boosts(
        &self,
        data: &GameData,
        session: &GameSession,
        creature: &CreatureInstance,
        content: Rect,
        mut y: f32,
    ) {
        let boosts = creature.boost_summary(data, &session.profile.inventory);
        draw_ui_text_ex(
            "When Ridden — the Boost",
            content.x,
            y,
            TextStyle::new(15.0, Color::new(0.75, 0.85, 0.55, 1.0)).params(),
        );
        y += 18.0;
        if boosts.is_empty() {
            draw_ui_text_ex(
                "faster Vigor and its strongest graft — no special surge yet",
                content.x,
                y,
                TextStyle::new(12.0, dark::TEXT_DIM).params(),
            );
        } else {
            for line in boosts.iter().take(4) {
                draw_ui_text_ex(
                    &format!("• {}", line),
                    content.x,
                    y,
                    TextStyle::new(12.0, dark::TEXT).params(),
                );
                y += 16.0;
            }
        }
    }

    fn draw_rider_progress(&self, content: Rect) {
        let y = content.bottom() - 44.0;
        draw_ui_text_ex(
            "Rider marks live in Codex → Status",
            content.x,
            y,
            TextStyle::new(15.0, dark::TEXT_BRIGHT).params(),
        );
        draw_ui_text_ex(
            "Keep this bench on the body: inspect mounts, choose replacements, or REMOVE explicitly.",
            content.x,
            y + 18.0,
            TextStyle::new(12.0, dark::TEXT_DIM).params(),
        );
    }

    /// The live war-body portrait — bare chassis, then bristling with grafts as
    /// they are mounted. This is the before/after of grafting made visible.
    fn draw_portrait(
        &self,
        data: &GameData,
        session: &GameSession,
        creature: &CreatureInstance,
        content: Rect,
    ) {
        let size = 158.0;
        let frame = Rect::new(content.right() - size, content.y + 24.0, size, size);
        draw_surface(
            frame,
            &SurfaceStyle::new(Color::new(0.055, 0.065, 0.085, 1.0))
                .with_border(1.0, Color::new(0.30, 0.34, 0.42, 0.6)),
        );
        let grafts = creature_art::grafts_for_creature(data, session, creature);
        creature_art::draw_war_body(
            frame.x + size * 0.5,
            frame.y + size * 0.52,
            46.0,
            creature.species(data),
            &grafts,
        );
        let caption = if grafts.is_empty() {
            "bare chassis".to_owned()
        } else {
            format!("grafted · {} part(s)", grafts.len())
        };
        draw_text_centered_in_box_ex(
            &caption,
            frame.x,
            frame.bottom() - 17.0,
            frame.w,
            14.0,
            TextStyle::new(12.0, dark::TEXT_DIM),
        );
    }

    fn draw_item_panel(
        &mut self,
        data: &GameData,
        session: &GameSession,
        mouse: Vec2,
        actions: &mut Vec<OutfitAction>,
    ) {
        let rect = Rect::new(838.0, 80.0, 424.0, LOGICAL_HEIGHT - 98.0);
        draw_surface_with_title(
            rect,
            Some("Graftware Stores"),
            &panel_style(),
            TextStyle::new(16.0, dark::TEXT),
        );
        let content = rect.inset(12.0);
        let mut view = Rect::new(content.x, content.y + 44.0, content.w, content.h - 44.0);

        let equipped = session.profile.equipped_item_ids();
        let slot_sel = self.selected_slot.as_ref();
        let creature = self
            .selected
            .and_then(|id| session.profile.roster.creature(id));
        // The selected creature's element — graftware sharing it synergizes
        // (`creature.md` §6). Used to flag good picks live.
        let creature_element = creature.map(|c| c.species(data).element);

        if let (Some((limb_id, slot)), Some(creature)) = (slot_sel, creature) {
            if let Some(assignment) = creature.assignment_at(limb_id, *slot) {
                let name = session
                    .profile
                    .inventory
                    .item(assignment.item_id)
                    .and_then(|item| data.graftware.get(&item.def_id))
                    .map(|def| def.name.as_str())
                    .unwrap_or("mounted part");
                draw_ui_text_ex(
                    &format!("Selected: {} — inspect or replace below", name),
                    content.x,
                    content.y + 56.0,
                    TextStyle::new(14.0, dark::TEXT_BRIGHT).params(),
                );
                if menu_button(
                    Rect::new(content.right() - 116.0, content.y + 34.0, 108.0, 44.0),
                    "REMOVE",
                    true,
                    mouse,
                ) {
                    actions.push(OutfitAction::Unequip {
                        creature: creature.id,
                        limb_id: limb_id.clone(),
                        slot: *slot,
                    });
                }
                view.y += 48.0;
                view.h -= 48.0;
            } else {
                draw_ui_text_ex(
                    "Empty slot selected — tap a compatible part to mount it",
                    content.x,
                    content.y + 56.0,
                    TextStyle::new(13.0, dark::TEXT_DIM).params(),
                );
                view.y += 42.0;
                view.h -= 42.0;
            }
        }

        let available = session
            .profile
            .inventory
            .items
            .iter()
            .filter(|item| !equipped.contains(&item.id))
            .count();
        let total_height = 10.0 + available as f32 * 50.0;
        self.item_scroll.update_at(view, total_height, mouse);
        let accepts_press = !self.item_scroll.absorbs_press();
        let action_mouse = if accepts_press {
            mouse
        } else {
            vec2(-10000.0, -10000.0)
        };
        let mut y = view.y + 10.0 - self.item_scroll.offset();
        for item in &session.profile.inventory.items {
            if equipped.contains(&item.id) {
                continue;
            }
            let Some(def) = data.graftware.get(&item.def_id) else {
                continue;
            };
            let row = Rect::new(content.x, y, content.w, 44.0);
            if !is_fully_visible(row, view) {
                y += 50.0;
                continue;
            }
            let hovered = row.contains_point(mouse);
            draw_surface(
                row,
                &SurfaceStyle::new(if hovered {
                    Color::new(0.14, 0.17, 0.22, 1.0)
                } else {
                    Color::new(0.10, 0.115, 0.15, 1.0)
                }),
            );
            let elem_label = def.element.map(|e| e.display_name()).unwrap_or("Neutral");
            draw_ui_text_ex(
                &format!(
                    "{}  ·  {} {}",
                    def.name,
                    def.weight.display_name(),
                    def.kind.display_name()
                ),
                row.x + 10.0,
                row.y + 18.0,
                TextStyle::new(
                    14.0,
                    if item.is_usable() {
                        dark::TEXT
                    } else {
                        dark::TEXT_DIM
                    },
                )
                .params(),
            );
            draw_ui_text_ex(
                &format!(
                    "draw {} · min pwr {} · {}",
                    def.power_draw, def.min_power, elem_label
                ),
                row.x + 10.0,
                row.y + 36.0,
                TextStyle::new(12.0, dark::TEXT_DIM).params(),
            );
            // Synergy flag: this part's element matches the creature's.
            if let (Some(ce), Some(ge)) = (creature_element, def.element) {
                if ce == ge {
                    draw_text_right(
                        "◆ synergy",
                        row.right() - 10.0,
                        row.y + 18.0,
                        TextStyle::new(13.0, element_color(ge)),
                    );
                }
            }

            if item.is_usable() {
                if let (Some((limb_id, slot)), Some(c)) = (slot_sel, creature) {
                    if accepts_press && hovered && is_mouse_button_released(MouseButton::Left) {
                        actions.push(OutfitAction::Equip {
                            creature: c.id,
                            limb_id: limb_id.clone(),
                            slot: *slot,
                            item: item.id,
                        });
                    }
                }
            } else {
                let cost = def.repair_cost();
                let btn = Rect::new(row.right() - 118.0, row.y + 2.0, 110.0, 40.0);
                if menu_button(
                    btn,
                    &format!("Repair {}", cost),
                    session.profile.inventory.scrip >= cost,
                    action_mouse,
                ) {
                    actions.push(OutfitAction::Repair(item.id));
                }
            }
            y += 50.0;
        }
        self.item_scroll.draw_scrollbar(view, total_height);
    }
}

fn panel_style() -> SurfaceStyle {
    SurfaceStyle::new(Color::new(0.08, 0.085, 0.105, 0.97))
        .with_border(1.0, Color::new(0.38, 0.45, 0.58, 0.65))
        .with_header(36.0, Color::new(0.105, 0.12, 0.15, 1.0))
        .with_header_divider(1.0, Color::new(0.38, 0.45, 0.58, 0.4))
}

trait PairDeref {
    fn as_deref_pair(&self) -> Option<(&str, usize)>;
}

impl PairDeref for Option<(String, usize)> {
    fn as_deref_pair(&self) -> Option<(&str, usize)> {
        self.as_ref().map(|(s, i)| (s.as_str(), *i))
    }
}
