//! View layer: screens read state and return intents; game logic applies them.

pub mod battle;
pub mod bestiary;
pub mod codex;
pub mod creature_art;
pub mod ledger;
pub mod outfit;
pub mod overworld;
pub mod settings;
pub mod settlement;
pub mod skin;
pub mod verdict;

use crate::data::species::Element;
use crate::data::GameData;
use crate::state::GameSession;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{
    button_rect_enabled_styled_ex_at, draw_ui_text_ex, ButtonStyle, ButtonTrigger, RectExt,
    TextStyle as ToolkitTextStyle, VirtualUi,
};

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;
/// Native/browser canvases below this size cannot keep the game's text and
/// touch controls readable at the fixed logical resolution.
pub const MIN_CANVAS_WIDTH: f32 = 960.0;
pub const MIN_CANVAS_HEIGHT: f32 = 540.0;
pub const TOUCH_TARGET: f32 = 44.0;

/// Convert the physical pointer position into the game's fixed logical canvas.
/// Update code uses this outside a `VirtualUi` draw frame for touch controls.
pub fn logical_mouse_position() -> Vec2 {
    VirtualUi::new(LOGICAL_WIDTH, LOGICAL_HEIGHT).mouse_position()
}

pub fn supported_viewport() -> bool {
    screen_width() >= MIN_CANVAS_WIDTH && screen_height() >= MIN_CANVAS_HEIGHT
}

/// Draw a recoverable message before entering the fixed-resolution UI when a
/// browser embeds the game below the declared minimum canvas size.
pub fn draw_viewport_warning() {
    set_default_camera();
    clear_background(dark::BACKGROUND);
    let width = screen_width();
    let height = screen_height();
    draw_rectangle(0.0, 0.0, width, height, Color::new(0.04, 0.05, 0.07, 1.0));
    draw_text(
        "IRON FAUNA",
        24.0,
        (height * 0.42).max(42.0),
        32.0,
        dark::TEXT_BRIGHT,
    );
    draw_text(
        "Enlarge the game window to continue.",
        24.0,
        (height * 0.42 + 38.0).max(80.0),
        18.0,
        dark::TEXT,
    );
    draw_text(
        format!(
            "Minimum canvas: {} × {}",
            MIN_CANVAS_WIDTH as i32, MIN_CANVAS_HEIGHT as i32
        ),
        24.0,
        (height * 0.42 + 68.0).max(112.0),
        15.0,
        dark::TEXT_DIM,
    );
}

pub fn logical_mouse_down(rect: Rect) -> bool {
    rect.contains_point(logical_mouse_position()) && is_mouse_button_down(MouseButton::Left)
}

pub fn logical_mouse_released(rect: Rect) -> bool {
    rect.contains_point(logical_mouse_position()) && is_mouse_button_released(MouseButton::Left)
}

/// Intents the menu returns to the game loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    NewGame,
    EnterWorld,
    StartDevBattle,
    Load,
    OpenSettings,
    ExitGame,
}

pub fn element_color(element: Element) -> Color {
    match element {
        Element::BioElectric => Color::new(0.95, 0.85, 0.30, 1.0),
        Element::Plant => Color::new(0.45, 0.80, 0.40, 1.0),
        Element::Rock => Color::new(0.62, 0.55, 0.45, 1.0),
        Element::Fire => Color::new(0.92, 0.45, 0.25, 1.0),
        Element::Water => Color::new(0.35, 0.60, 0.90, 1.0),
        Element::Poison => Color::new(0.70, 0.45, 0.85, 1.0),
    }
}

pub struct MenuContext<'a> {
    pub data: &'a GameData,
    pub session: &'a GameSession,
    pub save_exists: bool,
    pub ui: &'a VirtualUi,
}

pub fn draw_main_menu(ctx: &MenuContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = ctx.ui.mouse_position();

    // Title block — a skinned banner behind the wordmark when available.
    if skin::available() {
        skin::banner(Rect::new(72.0, 96.0, 460.0, 76.0), "IRON FAUNA", 52.0);
    } else {
        draw_ui_text_ex(
            "IRON FAUNA",
            80.0,
            160.0,
            TextStyle::new(64.0, Color::new(0.85, 0.88, 0.92, 1.0)).params(),
        );
    }
    draw_ui_text_ex(
        "hold the line. mind what it costs.",
        84.0,
        200.0,
        TextStyle::new(20.0, dark::TEXT_DIM).params(),
    );

    let stats = format!(
        "party {}/{} slots   ·   scrip {}   ·   {} battles",
        ctx.session.profile.roster.slots_used(ctx.data),
        ctx.data.balance.party_slot_budget,
        ctx.session.profile.inventory.scrip,
        ctx.session.battles_fought,
    );
    draw_ui_text_ex(
        &stats,
        84.0,
        240.0,
        TextStyle::new(16.0, dark::TEXT_DIM).params(),
    );

    let mut buttons = vec![
        ("Continue", UiAction::EnterWorld, ctx.save_exists),
        ("New Game", UiAction::NewGame, true),
        ("Load", UiAction::Load, ctx.save_exists),
        ("Settings", UiAction::OpenSettings, true),
        ("Exit Game", UiAction::ExitGame, true),
    ];
    // Capture-only tooling must not look like a progression option in a
    // published build. The harness still reaches it directly by scene name.
    if cfg!(debug_assertions) {
        buttons.push(("Dev Battle", UiAction::StartDevBattle, true));
    }

    // A skinned panel frames the button column when the sprite skin is loaded.
    if skin::available() {
        skin::panel(Rect::new(
            68.0,
            270.0,
            312.0,
            buttons.len() as f32 * 46.0 + 20.0,
        ));
    }
    for (i, (label, action, enabled)) in buttons.iter().enumerate() {
        let rect = Rect::new(84.0, 282.0 + i as f32 * 46.0, 280.0, 38.0);
        if menu_button(rect, label, *enabled, mouse) {
            actions.push(action.clone());
        }
    }

    // Party summary panel.
    let panel = Rect::new(520.0, 290.0, 660.0, 330.0);
    let style = SurfaceStyle::new(Color::new(0.08, 0.085, 0.105, 0.97))
        .with_border(1.0, Color::new(0.38, 0.45, 0.58, 0.65))
        .with_header(38.0, Color::new(0.105, 0.12, 0.15, 1.0))
        .with_header_divider(1.0, Color::new(0.38, 0.45, 0.58, 0.4));
    draw_surface_with_title(
        panel,
        Some("Traveling Party"),
        &style,
        TextStyle::new(17.0, dark::TEXT),
    );
    let content = panel.inset(18.0);
    let mut y = content.y + 44.0;
    for creature in ctx.session.profile.roster.party_members() {
        let species = creature.species(ctx.data);
        draw_circle(
            content.x + 12.0,
            y - 6.0,
            9.0,
            element_color(species.element),
        );
        draw_ui_text_ex(
            &format!(
                "{}  ·  {}  {}  ·  Power {}  Speed {}  ·  bond {:.1}",
                creature.display_name(ctx.data),
                species.size.display_name(),
                species.archetype.display_name(),
                species.power,
                species.speed,
                creature.bond,
            ),
            content.x + 32.0,
            y,
            TextStyle::new(16.0, dark::TEXT).params(),
        );
        y += 30.0;
    }
    draw_ui_text_ex(
        &format!(
            "scrip: {}   ·   parts owned: {}   ·   battles: {}",
            ctx.session.profile.inventory.scrip,
            ctx.session.profile.inventory.items.len(),
            ctx.session.battles_fought,
        ),
        content.x,
        content.bottom() - 14.0,
        TextStyle::new(15.0, dark::TEXT_DIM).params(),
    );

    actions
}

pub fn menu_button(rect: Rect, text: &str, enabled: bool, mouse: Vec2) -> bool {
    // Prefer the sprite skin when it's loaded; fall back to the flat draw.
    if skin::available() {
        return skin::button(rect, text, enabled, mouse);
    }
    button_rect_enabled_styled_ex_at(
        rect,
        text,
        enabled,
        &ButtonStyle::default_dark(),
        ToolkitTextStyle::new(
            18.0,
            if enabled {
                dark::TEXT_BRIGHT
            } else {
                dark::TEXT_DIM
            },
        ),
        ButtonTrigger::Release,
        mouse,
    )
}
