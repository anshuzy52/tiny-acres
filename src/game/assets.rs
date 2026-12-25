//! One-time loading of embedded atlases and fonts, plus atlas draw helpers.

use macroquad::prelude::*;
use macroquad::text::load_ttf_font_from_bytes;

pub struct Assets {
    pub tiles: Texture2D,
    pub crops: Texture2D,
    pub characters: Texture2D,
    pub icons: Texture2D,
    pub panel: Texture2D,
    pub button: Texture2D,
    pub button_hover: Texture2D,
    pub button_disabled: Texture2D,
    pub display_font: Option<Font>,
    pub ui_font: Option<Font>,
}

fn texture_from_png(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn smooth_texture_from_png(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Linear);
    texture
}

impl Assets {
    pub async fn load() -> Self {
        Self {
            tiles: texture_from_png(include_bytes!("../../assets/tiles/tiles_atlas.png")),
            crops: texture_from_png(include_bytes!("../../assets/crops/crops_atlas.png")),
            characters: texture_from_png(include_bytes!(
                "../../assets/characters/characters_atlas.png"
            )),
            icons: texture_from_png(include_bytes!("../../assets/ui/icons_atlas.png")),
            panel: smooth_texture_from_png(include_bytes!("../../assets/ui/panel.png")),
            button: smooth_texture_from_png(include_bytes!("../../assets/ui/button.png")),
            button_hover: smooth_texture_from_png(include_bytes!(
                "../../assets/ui/button_hover.png"
            )),
            button_disabled: smooth_texture_from_png(include_bytes!(
                "../../assets/ui/button_disabled.png"
            )),
            display_font: load_ttf_font_from_bytes(include_bytes!(
                "../../assets/fonts/Fredoka.ttf"
            ))
            .ok(),
            ui_font: load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/Nunito.ttf")).ok(),
        }
    }
}

/// Draws a square cell from a square-cell atlas. All game atlases use 16px cells.
pub fn draw_cell(
    texture: &Texture2D,
    columns: usize,
    index: usize,
    x: f32,
    y: f32,
    size: f32,
    tint: Color,
) {
    if size <= 0.0 || columns == 0 {
        return;
    }
    let cell = texture.width() / columns as f32;
    let col = (index % columns) as f32;
    let row = (index / columns) as f32;
    draw_texture_ex(
        texture,
        x,
        y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(Rect::new(col * cell, row * cell, cell, cell)),
            ..Default::default()
        },
    );
}

/// Draws a 24x24 panel/button texture as a 9-slice with 8px source corners.
pub fn draw_nine_slice(texture: &Texture2D, rect: Rect, corner: f32, tint: Color) {
    if rect.w <= 1.0 || rect.h <= 1.0 {
        return;
    }
    let b = corner.min(rect.w * 0.5).min(rect.h * 0.5);
    let src_x = [0.0, 8.0, 16.0];
    let dst_x = [rect.x, rect.x + b, rect.x + rect.w - b];
    let dst_w = [b, (rect.w - 2.0 * b).max(0.0), b];
    let dst_y = [rect.y, rect.y + b, rect.y + rect.h - b];
    let dst_h = [b, (rect.h - 2.0 * b).max(0.0), b];

    for row in 0..3 {
        for col in 0..3 {
            if dst_w[col] <= 0.0 || dst_h[row] <= 0.0 {
                continue;
            }
            draw_texture_ex(
                texture,
                dst_x[col],
                dst_y[row],
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dst_w[col], dst_h[row])),
                    source: Some(Rect::new(src_x[col], src_x[row], 8.0, 8.0)),
                    ..Default::default()
                },
            );
        }
    }
}
