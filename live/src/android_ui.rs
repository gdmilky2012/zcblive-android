//! Android-only UI pieces: the floating, semi-transparent ZCB button that
//! opens/closes the menu.

use egui::{
    pos2, vec2, Align2, Color32, ColorImage, Context, FontId, Id, Order, Rect, Sense, TextureOptions,
};
use std::time::{Duration, Instant};
use once_cell::sync::Lazy;
use parking_lot::Mutex;

/// 128x128 RGBA, already cropped to a circle (see `assets/button.rgba`).
const ICON_SIZE: usize = 128;
const ICON_RGBA: &[u8] = include_bytes!("../assets/button.rgba");

/// Size of the button in points.
const BUTTON_SIZE: f32 = 38.0;
/// Opacity while the button is not being touched (0..=255).
const IDLE_ALPHA: u8 = 105;

static ICON: Lazy<Mutex<Option<egui::TextureHandle>>> = Lazy::new(|| Mutex::new(None));

/// Draws the floating button. It is faded while idle and fully opaque while
/// it is pressed. It can be dragged around, `pos` keeps the position.
///
/// Returns `true` when the button was tapped.
pub fn show_menu_button(ctx: &Context, pos: &mut Option<[f32; 2]>) -> bool {
    let screen = ctx.screen_rect();
    let current = pos
        .map(|p| pos2(p[0], p[1]))
        .unwrap_or_else(|| pos2(10.0, screen.height() * 0.4));

    // keep it on screen (the screen size changes with the UI scale)
    let current = pos2(
        current.x.clamp(0.0, (screen.width() - BUTTON_SIZE).max(0.0)),
        current
            .y
            .clamp(0.0, (screen.height() - BUTTON_SIZE).max(0.0)),
    );

    let texture_id = {
        let mut icon = ICON.lock();
        icon.get_or_insert_with(|| {
            ctx.load_texture(
                "zcb_menu_button",
                ColorImage::from_rgba_unmultiplied([ICON_SIZE, ICON_SIZE], ICON_RGBA),
                TextureOptions::LINEAR,
            )
        })
        .id()
    };

    let mut tapped = false;
    let mut new_pos = current;
    egui::Area::new(Id::new("zcb_menu_button"))
        .order(Order::Foreground)
        .fixed_pos(current)
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(vec2(BUTTON_SIZE, BUTTON_SIZE), Sense::click_and_drag());

            egui_gl_hook::add_block_rect(rect);

            let alpha = if response.is_pointer_button_down_on() {
                255
            } else {
                IDLE_ALPHA
            };
            ui.painter().image(
                texture_id,
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::from_white_alpha(alpha),
            );

            if response.dragged() {
                new_pos += response.drag_delta();
            }
            if response.clicked() {
                tapped = true;
            }
        });

    if new_pos != current || pos.is_none() {
        *pos = Some([new_pos.x, new_pos.y]);
    }
    tapped
}


/// Focused text field + when it was last focused, so the helper bar can give
/// the focus back after a tap on it.
static LAST_FOCUS: Lazy<Mutex<Option<(Id, Instant)>>> = Lazy::new(|| Mutex::new(None));

fn bar_button(ui: &mut egui::Ui, label: &str, width: f32) -> bool {
    // not focusable: tapping it must not take the focus away from the text field
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, 34.0),
        Sense {
            click: true,
            drag: false,
            focusable: false,
        },
    );
    egui_gl_hook::add_block_rect(rect);
    let fill = if response.is_pointer_button_down_on() {
        Color32::from_gray(95)
    } else {
        Color32::from_gray(45)
    };
    ui.painter()
        .rect(rect, 6.0, fill, egui::Stroke::new(1.0_f32, Color32::from_gray(130)));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(16.0),
        Color32::WHITE,
    );
    response.clicked()
}

/// Small bar at the top of the screen with Del / Clear / Enter, shown while a
/// text field is being edited. The phone keyboard often loses track of the
/// text of the field (so Backspace/Enter stop working), these buttons always
/// work.
pub fn show_keyboard_bar(ctx: &Context) {
    let now = Instant::now();
    let focused = ctx.memory(|m| m.focused());
    let last = {
        let mut guard = LAST_FOCUS.lock();
        if ctx.wants_keyboard_input() {
            if let Some(id) = focused {
                *guard = Some((id, now));
            }
        }
        if let Some((_, t)) = *guard {
            if now.duration_since(t) > Duration::from_millis(1500) {
                *guard = None;
            }
        }
        *guard
    };
    let Some((focus_id, _)) = last else {
        return;
    };

    let screen = ctx.screen_rect();
    let width = 3.0 * 78.0 + 2.0 * 6.0;
    let pos = pos2((screen.width() - width) * 0.5, 4.0);
    let mut used = false;
    egui::Area::new(Id::new("zcb_keyboard_bar"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if bar_button(ui, "Del", 78.0) {
                    egui_gl_hook::push_backspace();
                    used = true;
                }
                if bar_button(ui, "Clear", 78.0) {
                    egui_gl_hook::push_clear_text();
                    used = true;
                }
                if bar_button(ui, "Enter", 78.0) {
                    egui_gl_hook::push_enter();
                    used = true;
                }
            });
        });
    if used {
        // keep the text field focused (and the soft keyboard open)
        ctx.memory_mut(|m| m.request_focus(focus_id));
        *LAST_FOCUS.lock() = Some((focus_id, now));
    }
}
