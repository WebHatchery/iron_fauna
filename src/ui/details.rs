//! Read-only lore inspection shared by town, duelist, and supply disclosures.

use crate::ui::menu_button;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

/// Returns a close intent. Call instead of the underlying screen so a release
/// cannot also activate a purchase, wager, or repair underneath the inspector.
pub fn draw_details(title: &str, description: &str, mouse: Vec2) -> bool {
    let rect = Rect::new(180.0, 130.0, 920.0, 460.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.08, 0.085, 0.11, 0.98))
            .with_border(1.0, Color::new(0.38, 0.45, 0.58, 0.65)),
    );
    draw_ui_text_ex(
        title,
        rect.x + 28.0,
        rect.y + 48.0,
        TextStyle::new(26.0, dark::TEXT_BRIGHT).params(),
    );
    draw_text_block(
        description,
        rect.x + 28.0,
        rect.y + 90.0,
        rect.w - 56.0,
        rect.h - 180.0,
        20.0,
        8.0,
        dark::TEXT,
    );
    let back = menu_button(
        Rect::new(rect.x + 28.0, rect.bottom() - 68.0, 164.0, 44.0),
        "Back",
        true,
        mouse,
    );
    back || macroquad_toolkit::menu::take_escape()
}
