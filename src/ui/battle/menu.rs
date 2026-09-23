//! The command menu: an Atelier/Suikoden-style turn interface layered over the
//! real-time engine. When the ridden creature can act, the field pauses and the
//! player picks a command (attack → weapon → target/part, utility, reinforce,
//! regrow, item, hop, stance). Per-weapon cooldowns are the delay between turns;
//! the clock only advances while the menu is closed.
//!
//! Keyboard handling lives in `menu/input.rs`, rendering in `menu/draw.rs`;
//! this parent owns the menu state, open/close scheduling, and the dynamic
//! option lists both sides consume.

mod draw;
mod input;

use super::BattleScreen;
use crate::combat::{CalledTarget, Side, UnitId, WeaponRef};
use crate::data::GameData;

/// Which panel the command menu is currently showing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Screen {
    Root,
    /// Pick which weapon (natural or a mount) to fire.
    Weapon,
    /// Pick the enemy and which part of it to strike, for the chosen weapon.
    Target,
    /// Pick a utility graft to trigger.
    Utility,
    /// Pick a potion or ammo to use.
    Item,
    /// Pick which fielded creature to ride.
    Hop,
    /// Flip a party creature's standing orders.
    Stance,
}

pub(super) struct MenuState {
    pub open: bool,
    pub screen: Screen,
    pub cursor: usize,
    /// Weapon chosen on the Weapon screen, awaiting a target on Target.
    pub pending_weapon: Option<WeaponRef>,
    /// Cursor into the target's part list on the Target screen.
    pub part_cursor: usize,
    /// The rider must hop off a cracked mount before anything else — Esc is
    /// disabled while this is set.
    pub forced_hop: bool,
    /// Set the frame a command resolves so a still-ready unit re-prompts
    /// (command chaining) without a manual keypress.
    pub just_acted: bool,
    /// Previous "can act" reading, for rising-edge auto-open in Wait mode.
    pub prev_ready: bool,
    /// First row currently visible in the bounded command panel.
    pub scroll: usize,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            open: false,
            screen: Screen::Root,
            cursor: 0,
            pending_weapon: None,
            part_cursor: 0,
            forced_hop: false,
            just_acted: false,
            prev_ready: false,
            scroll: 0,
        }
    }
}

/// A top-level command, filtered to what's currently possible.
#[derive(Clone, Copy)]
pub(super) enum RootCmd {
    Attack,
    Utility,
    Reinforce,
    Regrow,
    Item,
    Hop,
    Stance,
    Pass,
}

impl RootCmd {
    fn label(self) -> &'static str {
        match self {
            RootCmd::Attack => "Attack",
            RootCmd::Utility => "Utility",
            RootCmd::Reinforce => "Reinforce",
            RootCmd::Regrow => "Regrow limb",
            RootCmd::Item => "Item",
            RootCmd::Hop => "Ride another",
            RootCmd::Stance => "Orders",
            RootCmd::Pass => "Wait",
        }
    }
}

/// A strikeable spot on the target: its body, a bare limb, or a mounted graft.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Center,
    Limb(usize),
    Mount(usize),
}

impl Part {
    fn called(self) -> Option<CalledTarget> {
        match self {
            Part::Center => None,
            Part::Limb(li) => Some(CalledTarget::Limb(li)),
            Part::Mount(mi) => Some(CalledTarget::Mount(mi)),
        }
    }
}

impl BattleScreen {
    pub(super) const MENU_ROW_HEIGHT: f32 = 40.0;
    pub(super) const MENU_MAX_ROWS: usize = 8;

    pub(super) fn menu_rect(&self, row_count: usize, has_hint: bool) -> macroquad::prelude::Rect {
        let visible = row_count.clamp(1, Self::MENU_MAX_ROWS);
        let hint_height = if has_hint { 28.0 } else { 0.0 };
        let height =
            self.menu_rows_top() + visible as f32 * Self::MENU_ROW_HEIGHT + hint_height + 58.0;
        macroquad::prelude::Rect::new(
            crate::ui::LOGICAL_WIDTH - 460.0,
            86.0,
            436.0,
            height.min(crate::ui::LOGICAL_HEIGHT - 104.0),
        )
    }

    pub(super) fn menu_rows_top(&self) -> f32 {
        if self.menu.screen == Screen::Target {
            98.0
        } else {
            50.0
        }
    }

    pub(super) fn visible_row_range(&self, row_count: usize) -> std::ops::Range<usize> {
        let max_start = row_count.saturating_sub(Self::MENU_MAX_ROWS);
        let start = self.menu.scroll.min(max_start);
        start..(start + row_count.saturating_sub(start).min(Self::MENU_MAX_ROWS))
    }

    pub(super) fn keep_cursor_visible(&mut self, row_count: usize) {
        let max_start = row_count.saturating_sub(Self::MENU_MAX_ROWS);
        if self.menu.cursor < self.menu.scroll {
            self.menu.scroll = self.menu.cursor;
        } else if self.menu.cursor >= self.menu.scroll + Self::MENU_MAX_ROWS {
            self.menu.scroll = self.menu.cursor + 1 - Self::MENU_MAX_ROWS;
        }
        self.menu.scroll = self.menu.scroll.min(max_start);
    }

    pub(super) fn menu_footer_rects(
        rect: macroquad::prelude::Rect,
    ) -> [macroquad::prelude::Rect; 4] {
        let y = rect.bottom() - 50.0;
        [
            macroquad::prelude::Rect::new(rect.x + 12.0, y, 92.0, 38.0),
            macroquad::prelude::Rect::new(rect.x + 112.0, y, 92.0, 38.0),
            macroquad::prelude::Rect::new(rect.x + 212.0, y, 92.0, 38.0),
            macroquad::prelude::Rect::new(rect.x + 312.0, y, 112.0, 38.0),
        ]
    }

    pub(super) fn target_switch_rects(
        rect: macroquad::prelude::Rect,
    ) -> [macroquad::prelude::Rect; 2] {
        [
            macroquad::prelude::Rect::new(rect.x + 12.0, rect.y + 44.0, 196.0, 44.0),
            macroquad::prelude::Rect::new(rect.x + 220.0, rect.y + 44.0, 204.0, 44.0),
        ]
    }
    // ------------------------------------------------------------------
    // Open / close scheduling
    // ------------------------------------------------------------------

    /// Whether the ridden creature has a cooldown-gated action available right
    /// now. Drives auto-open; always-available actions (hop, stance, item) are
    /// deliberately excluded so readiness actually toggles with the clock.
    fn ridden_ready(&self, data: &GameData) -> bool {
        let Some(id) = self.battle.ridden_unit() else {
            return false;
        };
        if !self.battle.is_commandable(id) {
            return false;
        }
        let u = &self.battle.units[id];
        let weapon_ready = u.natural_cooldown <= 0.0
            || u.weapon_mounts(data)
                .iter()
                .any(|&m| u.mounts[m].cooldown <= 0.0 && u.vigor >= 1.0);
        let reinforce_ready =
            u.reinforce_cooldown <= 0.0 && u.vigor >= data.balance.vigor.reinforce_cost;
        let can_regrow = u.regrow_target.is_none() && u.limbs.iter().any(|l| l.severed);
        let utility_ready = u.mounts.iter().any(|m| {
            m.usable()
                && u.limbs[m.limb_index].intact()
                && m.cooldown <= 0.0
                && data
                    .graftware
                    .get(&m.def_id)
                    .and_then(|d| d.effect)
                    .is_some_and(|e| e.is_triggered())
        });
        weapon_ready || reinforce_ready || can_regrow || utility_ready
    }

    /// Decide whether the menu should open this frame (called before the sim
    /// advances). Handles the forced rider-hop, Wait auto-open, and chaining.
    pub(super) fn schedule_menu(&mut self, data: &GameData) {
        if self.battle.over() {
            self.menu.open = false;
            return;
        }

        // Rider thrown into the open (`combat.md` §7): the only move is to hop.
        if self.battle.rider.exposed() {
            if !self.menu.open {
                self.menu = MenuState {
                    open: true,
                    screen: Screen::Hop,
                    forced_hop: true,
                    ..Default::default()
                };
            }
            self.menu.prev_ready = false;
            return;
        }

        let ready = self.ridden_ready(data);
        if self.pace == crate::state::PaceSetting::Wait
            && !self.menu.open
            && !self.manual_pause
            && ready
            && (self.menu.just_acted || !self.menu.prev_ready)
        {
            self.open_root();
        }
        self.menu.just_acted = false;
        self.menu.prev_ready = ready;
    }

    pub(super) fn open_root(&mut self) {
        self.menu.open = true;
        self.menu.screen = Screen::Root;
        self.menu.cursor = 0;
        self.menu.pending_weapon = None;
        self.menu.forced_hop = false;
        self.menu.scroll = 0;
    }

    /// A command resolved: close the menu, let the clock breathe, and re-prompt
    /// next frame if the unit can still act.
    fn after_command(&mut self) {
        self.menu.open = false;
        self.menu.pending_weapon = None;
        self.menu.just_acted = true;
    }

    // ------------------------------------------------------------------
    // Dynamic option lists
    // ------------------------------------------------------------------

    fn root_commands(&self, data: &GameData) -> Vec<RootCmd> {
        let mut cmds = vec![RootCmd::Attack];
        let Some(id) = self.battle.ridden_unit() else {
            return vec![RootCmd::Hop];
        };
        let u = &self.battle.units[id];
        let has_utility = u.mounts.iter().any(|m| {
            m.usable()
                && u.limbs[m.limb_index].intact()
                && data
                    .graftware
                    .get(&m.def_id)
                    .and_then(|d| d.effect)
                    .is_some_and(|e| e.is_triggered())
        });
        if has_utility {
            cmds.push(RootCmd::Utility);
        }
        cmds.push(RootCmd::Reinforce);
        if u.limbs.iter().any(|l| l.severed) {
            cmds.push(RootCmd::Regrow);
        }
        if !self.battle.usable_potions(data).is_empty() || !self.battle.usable_ammo(data).is_empty()
        {
            cmds.push(RootCmd::Item);
        }
        if self.battle.alive_on(Side::Player).len() > 1 {
            cmds.push(RootCmd::Hop);
        }
        cmds.push(RootCmd::Stance);
        cmds.push(RootCmd::Pass);
        cmds
    }

    /// Weapons the ridden unit can pick from: natural melee first, then mounts.
    pub(super) fn weapon_list(&self, data: &GameData) -> Vec<WeaponRef> {
        let Some(id) = self.battle.ridden_unit() else {
            return Vec::new();
        };
        let mut list = vec![WeaponRef::Natural];
        for m in self.battle.units[id].weapon_mounts(data) {
            list.push(WeaponRef::Mount(m));
        }
        list
    }

    /// The parts of the current target a shot can be aimed at.
    pub(super) fn part_list(&self) -> Vec<Part> {
        let mut parts = vec![Part::Center];
        let Some(t) = self.battle.units.get(self.target) else {
            return parts;
        };
        for (mi, m) in t.mounts.iter().enumerate() {
            if m.usable() && t.limbs[m.limb_index].intact() {
                parts.push(Part::Mount(mi));
            }
        }
        for li in t.intact_limbs() {
            parts.push(Part::Limb(li));
        }
        parts
    }

    /// Utility grafts the ridden unit can trigger right now.
    fn utility_list(&self, data: &GameData) -> Vec<usize> {
        let Some(id) = self.battle.ridden_unit() else {
            return Vec::new();
        };
        let u = &self.battle.units[id];
        u.mounts
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m.usable()
                    && u.limbs[m.limb_index].intact()
                    && data
                        .graftware
                        .get(&m.def_id)
                        .and_then(|d| d.effect)
                        .is_some_and(|e| e.is_triggered())
            })
            .map(|(i, _)| i)
            .collect()
    }

    // ------------------------------------------------------------------
    // Small helpers
    // ------------------------------------------------------------------

    pub(super) fn weapon_ready(&self, data: &GameData, weapon: WeaponRef) -> bool {
        let Some(id) = self.battle.ridden_unit() else {
            return false;
        };
        let u = &self.battle.units[id];
        match weapon {
            WeaponRef::Natural => u.natural_cooldown <= 0.0 && u.vigor >= 2.0,
            WeaponRef::Mount(m) => {
                u.mounts
                    .get(m)
                    .is_some_and(|mt| mt.usable() && mt.cooldown <= 0.0)
                    && data
                        .graftware
                        .get(&u.mounts[m].def_id)
                        .is_some_and(|d| u.vigor >= d.vigor_cost)
            }
        }
    }

    pub(super) fn root_row(&self, data: &GameData, command: RootCmd) -> (String, bool) {
        let Some(id) = self.battle.ridden_unit() else {
            return (command.label().to_owned(), matches!(command, RootCmd::Hop));
        };
        let u = &self.battle.units[id];
        match command {
            RootCmd::Attack => (
                "Attack".to_owned(),
                self.weapon_list(data)
                    .iter()
                    .any(|weapon| self.weapon_ready(data, *weapon)),
            ),
            RootCmd::Reinforce => {
                let ready =
                    u.reinforce_cooldown <= 0.0 && u.vigor >= data.balance.vigor.reinforce_cost;
                let reason = if u.reinforce_cooldown > 0.0 {
                    format!("cooldown {:.1}s", u.reinforce_cooldown)
                } else if u.vigor < data.balance.vigor.reinforce_cost {
                    format!("need {:.0} vigor", data.balance.vigor.reinforce_cost)
                } else {
                    "ready".to_owned()
                };
                (
                    format!(
                        "Reinforce · cost {:.0} vigor — {}",
                        data.balance.vigor.reinforce_cost, reason
                    ),
                    ready,
                )
            }
            RootCmd::Regrow => (
                "Regrow limb · cost varies with damage".to_owned(),
                u.regrow_target.is_none() && u.limbs.iter().any(|limb| limb.severed),
            ),
            RootCmd::Item => (
                "Item".to_owned(),
                self.battle.potion_ready() || !self.battle.usable_ammo(data).is_empty(),
            ),
            RootCmd::Utility | RootCmd::Hop | RootCmd::Stance | RootCmd::Pass => {
                (command.label().to_owned(), true)
            }
        }
    }

    pub(super) fn utility_status(&self, data: &GameData, mount: usize) -> (bool, String) {
        let Some(id) = self.battle.ridden_unit() else {
            return (false, "no rider".to_owned());
        };
        let u = &self.battle.units[id];
        let Some(m) = u.mounts.get(mount) else {
            return (false, "missing graft".to_owned());
        };
        let Some(def) = data.graftware.get(&m.def_id) else {
            return (false, "missing definition".to_owned());
        };
        let vigor_cost = def.effect.and_then(|effect| match effect {
            crate::data::graftware::GraftEffect::Heal { vigor_cost, .. }
            | crate::data::graftware::GraftEffect::ShieldCore { vigor_cost, .. } => {
                Some(vigor_cost)
            }
            _ => None,
        });
        let status = if !m.usable() {
            "graft damaged".to_owned()
        } else if !u.limbs[m.limb_index].intact() {
            "limb lost".to_owned()
        } else if m.cooldown > 0.0 {
            format!("cooldown {:.1}s", m.cooldown)
        } else if let Some(cost) = vigor_cost.filter(|cost| u.vigor < *cost) {
            format!("need {:.0} vigor", cost)
        } else {
            "ready".to_owned()
        };
        (status == "ready", status)
    }

    pub(super) fn ensure_valid_target(&mut self) {
        let alive = self.battle.alive_on(Side::Enemy);
        if !alive.contains(&self.target) {
            if let Some(&first) = alive.first() {
                self.target = first;
            }
        }
    }

    fn hop_targets(&self) -> Vec<UnitId> {
        let current = self.battle.ridden_unit();
        self.battle
            .alive_on(Side::Player)
            .into_iter()
            .filter(|&u| Some(u) != current)
            .collect()
    }

    fn graft_name<'a>(&self, data: &'a GameData, def_id: &'a str) -> &'a str {
        data.graftware
            .get(def_id)
            .map(|d| d.name.as_str())
            .unwrap_or("graft")
    }
}
