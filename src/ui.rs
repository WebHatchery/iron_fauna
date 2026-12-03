//! View layer: screens read state and return intents; game logic applies them.

pub mod battle;
pub mod bestiary;
pub mod codex;
pub mod creature_art;
mod details;
pub mod ledger;
pub mod outfit;
pub mod overworld;
pub mod settings;
pub mod settlement;
pub mod skin;
pub mod verdict;

use crate::data::species::Element;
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
    OpenOptions,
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
    pub save_exists: bool,
    pub ui: &'a VirtualUi,
}

pub fn draw_main_menu(ctx: &MenuContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = ctx.ui.mouse_position();

    // Title block — a skinned banner behind the wordmark when available.
    if skin::available() {
        skin::banner(Rect::new(410.0, 96.0, 460.0, 76.0), "IRON FAUNA", 52.0);
    } else {
        draw_ui_text_ex(
            "IRON FAUNA",
            418.0,
            160.0,
            TextStyle::new(64.0, Color::new(0.85, 0.88, 0.92, 1.0)).params(),
        );
    }
    draw_ui_text_ex(
        "hold the line. mind what it costs.",
        422.0,
        200.0,
        TextStyle::new(20.0, dark::TEXT_DIM).params(),
    );

    let mut buttons = vec![
        ("Continue", UiAction::EnterWorld, ctx.save_exists),
        ("New Game", UiAction::NewGame, true),
        ("Load", UiAction::Load, ctx.save_exists),
        ("Settings", UiAction::OpenSettings, true),
        ("Options", UiAction::OpenOptions, true),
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
            410.0,
            246.0,
            460.0,
            buttons.len() as f32 * 46.0 + 20.0,
        ));
    }
    for (i, (label, action, enabled)) in buttons.iter().enumerate() {
        let rect = Rect::new(426.0, 258.0 + i as f32 * 46.0, 428.0, 38.0);
        if menu_button(rect, label, *enabled, mouse) {
            actions.push(action.clone());
        }
    }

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
