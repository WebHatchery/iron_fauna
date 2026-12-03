//! The Codex — a Tab-opened overview the rider carries everywhere but battle:
//! status, corelings, party order, quests, and the journal. A pure view layer
//! that reads state and returns intents; `game.rs` applies them.

mod items;
mod tabs;

use crate::data::GameData;
use crate::state::GameSession;
use crate::ui::{menu_button, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{draw_ui_text_ex, RectExt, VirtualUi};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexTab {
    Status,
    Corelings,
    Party,
    Items,
    Equipment,
    Quests,
    Journal,
    System,
}

impl CodexTab {
    pub const ALL: [CodexTab; 7] = [
        CodexTab::Status,
        CodexTab::Corelings,
        CodexTab::Party,
        CodexTab::Items,
        CodexTab::Equipment,
        CodexTab::Quests,
        CodexTab::Journal,
    ];

    fn label(self) -> &'static str {
        match self {
            CodexTab::Status => "Status",
            CodexTab::Corelings => "Corelings",
            CodexTab::Party => "Party",
            CodexTab::Items => "Items",
            CodexTab::Equipment => "Equipment",
            CodexTab::Quests => "Quests",
            CodexTab::Journal => "Journal",
            CodexTab::System => "System",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodexAction {
    InspectItem(String),
    CloseItemDetails,
    Close,
    Show(CodexTab),
    Select(u64),
    MoveUp(u64),
    MoveDown(u64),
    ToParty(u64),
    ToStorage(u64),
    /// Open the grafting bench (settlement only).
    OpenBench,
    /// Open the collection bestiary and return to this Codex.
    OpenBestiary,
    /// Spend a field-repair kit on the first damaged graft.
    FieldRepair,
    /// Write the current run to its save slot.
    Save,
    /// Restore the run from its save slot.
    Load,
    /// Quit the game to desktop.
    ExitGame,
}

pub struct CodexScreen {
    pub tab: CodexTab,
    /// Currently inspected coreling (Corelings tab).
    pub selected: Option<u64>,
    pub(crate) selected_item: Option<String>,
    /// Set when opened from a settlement, so closing returns there.
    pub return_settlement: Option<String>,
    scroll: ScrollArea,
    item_scroll: ScrollArea,
}

impl CodexScreen {
    pub fn new(session: &GameSession, return_settlement: Option<String>) -> Self {
        Self {
            tab: CodexTab::Status,
            selected: session.profile.roster.party.first().copied(),
            selected_item: None,
            return_settlement,
            scroll: ScrollArea::new(),
            item_scroll: ScrollArea::new(),
        }
    }

    pub fn draw(
        &mut self,
        data: &GameData,
        session: &GameSession,
        ui: &VirtualUi,
    ) -> Vec<CodexAction> {
        let mut actions = Vec::new();
        let mouse = ui.mouse_position();
        clear_background(Color::new(0.05, 0.055, 0.07, 1.0));

        if let Some(id) = &self.selected_item {
            if data.items.get(id).is_none_or(|item| {
                super::details::draw_details(&item.name, &item.description, mouse)
            }) {
                actions.push(CodexAction::CloseItemDetails);
            }
            return actions;
        }

        if macroquad_toolkit::menu::take_escape() || is_key_pressed(KeyCode::Tab) {
            actions.push(CodexAction::Close);
        }
        // Number keys jump straight to a tab.
        for (i, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
        ]
        .into_iter()
        .enumerate()
        {
            if is_key_pressed(key) {
                actions.push(CodexAction::Show(CodexTab::ALL[i]));
            }
        }

        self.draw_tab_bar(mouse, &mut actions, &data.config.controls.codex);

        // A dark surface for the body — the tab text is light-on-dark, so the
        // cream skin panel (great behind buttons) would wash it out here.
        let body = Rect::new(24.0, 132.0, LOGICAL_WIDTH - 48.0, LOGICAL_HEIGHT - 156.0);
        draw_surface(
            body,
            &SurfaceStyle::new(Color::new(0.08, 0.085, 0.11, 0.98))
                .with_border(1.0, Color::new(0.35, 0.4, 0.5, 0.6)),
        );
        let view = body.inset(22.0);
        let total_height = self.content_height(data, session, view.h);
        self.scroll.update_at(view, total_height, mouse);
        let content = Rect::new(
            view.x,
            view.y + 12.0 - self.scroll.offset(),
            view.w,
            view.h - 12.0,
        );
        let content_mouse = if self.scroll.absorbs_press() {
            vec2(-10000.0, -10000.0)
        } else {
            mouse
        };
        let at_settlement = self.return_settlement.is_some();
        match self.tab {
            CodexTab::Status => tabs::status(data, session, content),
            CodexTab::Corelings => {
                tabs::corelings(self, data, session, content, content_mouse, &mut actions)
            }
            CodexTab::Party => tabs::party(data, session, content, content_mouse, &mut actions),
            CodexTab::Items => {
                items::draw(self, data, session, content, content_mouse, &mut actions)
            }
            CodexTab::Equipment => tabs::equipment(
                data,
                session,
                content,
                at_settlement,
                content_mouse,
                &mut actions,
            ),
            CodexTab::Quests => tabs::quests(data, session, content),
            CodexTab::Journal => tabs::journal(data, session, content),
            CodexTab::System => tabs::system(content, content_mouse, &mut actions),
        }
        // Macroquad's immediate renderer has no scissor rectangle. Paint the
        // body margins back over scrolled content, then keep a visible drag
        // handle at the edge of the collection/history viewport.
        let body_fill = Color::new(0.08, 0.085, 0.11, 0.98);
        draw_rectangle(body.x, body.y, body.w, view.y - body.y, body_fill);
        draw_rectangle(
            body.x,
            view.bottom(),
            body.w,
            body.bottom() - view.bottom(),
            body_fill,
        );
        self.scroll.draw_scrollbar(view, total_height);
        actions
    }

    fn content_height(&self, _data: &GameData, session: &GameSession, view_height: f32) -> f32 {
        let height = match self.tab {
            CodexTab::Status => 560.0 + session.profile.rider.duel_ranks.len() as f32 * 18.0,
            CodexTab::Corelings => 220.0 + session.profile.roster.creatures.len() as f32 * 44.0,
            CodexTab::Party => {
                100.0
                    + session.profile.roster.party.len() as f32 * 52.0
                    + session.profile.roster.stored().count() as f32 * 46.0
            }
            CodexTab::Items => view_height,
            CodexTab::Equipment => {
                120.0
                    + session
                        .profile
                        .roster
                        .party_members()
                        .map(|creature| creature.loadout.len() as f32 * 18.0 + 36.0)
                        .sum::<f32>()
            }
            CodexTab::Quests => {
                140.0
                    + (session.quests.active.len() + session.quests.ready.len()) as f32 * 42.0
                    + session.quests.done.len() as f32 * 22.0
            }
            CodexTab::Journal => 100.0 + session.journal.len() as f32 * 22.0,
            CodexTab::System => 260.0,
        };
        height.max(view_height)
    }

    fn draw_tab_bar(&self, mouse: Vec2, actions: &mut Vec<CodexAction>, control_hint: &str) {
        draw_ui_text_ex(
            "CODEX",
            28.0,
            48.0,
            TextStyle::new(30.0, Color::new(0.88, 0.86, 0.80, 1.0)).params(),
        );
        draw_ui_text_ex(
            control_hint,
            190.0,
            44.0,
            TextStyle::new(15.0, dark::TEXT_DIM).params(),
        );
        if menu_button(
            Rect::new(LOGICAL_WIDTH - 188.0, 14.0, 160.0, 44.0),
            "CLOSE CODEX",
            true,
            mouse,
        ) {
            actions.push(CodexAction::Close);
        }
        let bw = 132.0;
        for (i, tab) in CodexTab::ALL.into_iter().enumerate() {
            let rect = Rect::new(28.0 + i as f32 * (bw + 8.0), 76.0, bw, 44.0);
            if tab == self.tab {
                // Highlight the active tab with an accent bar under it.
                draw_rectangle(
                    rect.x,
                    rect.bottom() + 2.0,
                    rect.w,
                    4.0,
                    Color::new(0.60, 0.75, 0.95, 1.0),
                );
            }
            if menu_button(rect, tab.label(), true, mouse) {
                actions.push(CodexAction::Show(tab));
            }
        }
        let bestiary = Rect::new(LOGICAL_WIDTH - 270.0, 76.0, 120.0, 44.0);
        if menu_button(bestiary, "BESTIARY", true, mouse) {
            actions.push(CodexAction::OpenBestiary);
        }
        let utility = Rect::new(LOGICAL_WIDTH - 140.0, 76.0, 112.0, 44.0);
        if menu_button(utility, "RUN & SAVE", true, mouse) {
            actions.push(CodexAction::Show(CodexTab::System));
        }
    }
}
