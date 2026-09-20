use super::OutfitScreen;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

impl OutfitScreen {
    pub(super) fn draw_help(&self) {
        let rect = Rect::new(250.0, 150.0, 780.0, 390.0);
        draw_surface(
            rect,
            &SurfaceStyle::new(Color::new(0.06, 0.07, 0.09, 0.98))
                .with_border(1.5, Color::new(0.55, 0.62, 0.72, 0.9)),
        );
        draw_ui_text_ex(
            "BENCH HELP",
            rect.x + 26.0,
            rect.y + 42.0,
            TextStyle::new(26.0, dark::TEXT_BRIGHT).params(),
        );
        let lines = [
            ("CREATURE", "Tap a roster row to choose the war-body."),
            (
                "MOUNT",
                "Tap a slot to inspect it without removing its part.",
            ),
            ("PART", "Choose a compatible part to replace or mount it."),
            (
                "REMOVE / REPAIR",
                "Use the visible action beside the selected part.",
            ),
        ];
        let mut y = rect.y + 92.0;
        for (label, body) in lines {
            draw_ui_text_ex(
                label,
                rect.x + 28.0,
                y,
                TextStyle::new(16.0, Color::new(0.75, 0.85, 0.55, 1.0)).params(),
            );
            draw_ui_text_ex(
                body,
                rect.x + 210.0,
                y,
                TextStyle::new(16.0, dark::TEXT).params(),
            );
            y += 48.0;
        }
        draw_ui_text_ex(
            "Tap HELP again or press Esc to close",
            rect.x + 28.0,
            rect.bottom() - 24.0,
            TextStyle::new(14.0, dark::TEXT_DIM).params(),
        );
    }
}
