use cosmic_text::{Align, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap};
use tiny_skia::{Color, Pixmap, Transform};

use crate::model::HexColor;
use crate::render::canvas::{fill_rounded_rect, stroke_rounded_rect};

#[derive(Debug, Clone, Copy)]
pub struct TextDrawParams<'a> {
    pub x: f32,
    pub y: f32,
    pub max_width: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub color: HexColor,
    pub family: &'a str,
    pub bold: bool,
    pub align: Align,
    pub max_lines: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn measure_text_height(
    font_system: &mut FontSystem,
    text: &str,
    max_width: f32,
    font_size: f32,
    line_height: f32,
    family: &str,
    bold: bool,
    align: Align,
    max_lines: Option<usize>,
) -> f32 {
    if text.trim().is_empty() {
        return 0.0;
    }
    let mut buffer = Buffer::new(font_system, Metrics::new(font_size.max(6.0), line_height.max(8.0)));
    buffer.set_wrap(Wrap::WordOrGlyph);
    buffer.set_size(Some(max_width.max(10.0)), None);
    let attrs = build_attrs(family, bold);
    buffer.set_text(text, &attrs, Shaping::Advanced, Some(align));
    buffer.shape_until_scroll(font_system, false);

    let mut bottom = 0.0f32;
    for (count, run) in buffer.layout_runs().enumerate() {
        if let Some(limit) = max_lines
            && count >= limit
        {
            break;
        }
        bottom = run.line_top + run.line_height;
    }
    bottom
}

pub fn draw_text(
    pixmap: &mut Pixmap,
    font_system: &mut FontSystem,
    swash_cache: &mut SwashCache,
    text: &str,
    params: TextDrawParams<'_>,
) -> f32 {
    if text.trim().is_empty() {
        return 0.0;
    }
    let mut buffer = Buffer::new(
        font_system,
        Metrics::new(params.font_size.max(6.0), params.line_height.max(8.0)),
    );
    buffer.set_wrap(Wrap::WordOrGlyph);
    buffer.set_size(Some(params.max_width.max(10.0)), None);
    let attrs = build_attrs(params.family, params.bold);
    buffer.set_text(text, &attrs, Shaping::Advanced, Some(params.align));
    buffer.shape_until_scroll(font_system, false);

    let text_color = cosmic_text::Color::rgba(
        params.color.r,
        params.color.g,
        params.color.b,
        params.color.a,
    );
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let data = pixmap.data_mut();

    let mut max_bottom = 0.0f32;

    for (line_count, run) in buffer.layout_runs().enumerate() {
        if let Some(limit) = params.max_lines
            && line_count >= limit
        {
            break;
        }
        max_bottom = run.line_top + run.line_height;
        for glyph in run.glyphs.iter() {
            let physical = glyph.physical((params.x, params.y + run.line_y), 1.0);
            swash_cache.with_pixels(
                font_system,
                physical.cache_key,
                text_color,
                |gx, gy, gcolor| {
                    let ga = gcolor.a();
                    if ga == 0 {
                        return;
                    }
                    let px = physical.x + gx;
                    let py = physical.y + gy;
                    if px < 0 || py < 0 || px >= pw || py >= ph {
                        return;
                    }
                    let idx = ((py * pw + px) * 4) as usize;
                    let src_a = ga as f32 / 255.0;
                    let src_r = (gcolor.r() as f32 / 255.0) * src_a;
                    let src_g = (gcolor.g() as f32 / 255.0) * src_a;
                    let src_b = (gcolor.b() as f32 / 255.0) * src_a;

                    let dst_r = data[idx] as f32 / 255.0;
                    let dst_g = data[idx + 1] as f32 / 255.0;
                    let dst_b = data[idx + 2] as f32 / 255.0;
                    let dst_a = data[idx + 3] as f32 / 255.0;

                    let inv = 1.0 - src_a;
                    data[idx] = ((src_r + dst_r * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                    data[idx + 1] = ((src_g + dst_g * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                    data[idx + 2] = ((src_b + dst_b * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                    data[idx + 3] = ((src_a + dst_a * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                },
            );
        }
    }

    max_bottom
}

pub fn measure_single_line_width(
    font_system: &mut FontSystem,
    text: &str,
    font_size: f32,
    family: &str,
    bold: bool,
) -> f32 {
    if text.trim().is_empty() {
        return 0.0;
    }
    let mut buffer = Buffer::new(
        font_system,
        Metrics::new(font_size.max(6.0), (font_size * 1.3).max(8.0)),
    );
    buffer.set_wrap(Wrap::None);
    buffer.set_size(Some(4096.0), None);
    let attrs = build_attrs(family, bold);
    buffer.set_text(text, &attrs, Shaping::Advanced, Some(Align::Left));
    buffer.shape_until_scroll(font_system, false);
    buffer
        .layout_runs()
        .next()
        .map(|r| r.line_w)
        .unwrap_or(0.0)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_badge_pill(
    pixmap: &mut Pixmap,
    font_system: &mut FontSystem,
    swash_cache: &mut SwashCache,
    text: &str,
    center_or_left_x: f32,
    y: f32,
    max_width: f32,
    font_size: f32,
    bg_color: HexColor,
    text_color: HexColor,
    family: &str,
    centered: bool,
) -> f32 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    let upper = trimmed.to_uppercase();
    let pad_x = font_size * 1.1;
    let pad_y = font_size * 0.48;
    let raw_w = measure_single_line_width(font_system, &upper, font_size, family, true);
    let pill_w = (raw_w + pad_x * 2.0).min(max_width).max(font_size * 3.0);
    let pill_h = font_size * 1.2 + pad_y * 2.0;
    let pill_x = if centered {
        center_or_left_x - pill_w * 0.5
    } else {
        center_or_left_x
    };

    fill_rounded_rect(
        pixmap,
        pill_x,
        y,
        pill_w,
        pill_h,
        pill_h * 0.5,
        bg_color.to_skia_color(),
        Transform::identity(),
    );
    let border_col = Color::from_rgba8(text_color.r, text_color.g, text_color.b, 55);
    stroke_rounded_rect(
        pixmap,
        pill_x,
        y,
        pill_w,
        pill_h,
        pill_h * 0.5,
        (font_size * 0.075).max(0.8),
        border_col,
        Transform::identity(),
    );

    draw_text(
        pixmap,
        font_system,
        swash_cache,
        &upper,
        TextDrawParams {
            x: pill_x + pad_x * 0.5,
            y: y + pad_y * 0.92,
            max_width: pill_w - pad_x,
            font_size,
            line_height: font_size * 1.2,
            color: text_color,
            family,
            bold: true,
            align: Align::Center,
            max_lines: Some(1),
        },
    );

    pill_h
}

fn build_attrs<'a>(family: &'a str, bold: bool) -> Attrs<'a> {
    let base = Attrs::new();
    let fam = if family.trim().is_empty() || family.eq_ignore_ascii_case("sans-serif") {
        Family::SansSerif
    } else {
        Family::Name(family)
    };
    base.family(fam)
        .weight(if bold { Weight::BOLD } else { Weight::NORMAL })
}

/// Resolves a font family suited for the requested locale and script.
/// When the user selects `"Sans-Serif"` / `"Auto"` (or leaves `"DejaVu Sans"`
/// active on non-Latin locales such as CJK, Thai, or Hindi), this scans the
/// loaded `fontdb` to pick a crisp native system font for that script.
pub fn resolve_locale_font(font_system: &FontSystem, requested: &str, locale: &str) -> String {
    let trimmed = requested.trim();
    let is_auto = trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("sans-serif")
        || trimmed.eq_ignore_ascii_case("auto");
    let lower_loc = locale.trim().to_ascii_lowercase().replace('_', "-");
    let needs_non_latin = lower_loc.starts_with("ja")
        || lower_loc.starts_with("ko")
        || lower_loc.starts_with("zh")
        || lower_loc.starts_with("th")
        || lower_loc.starts_with("ar")
        || lower_loc.starts_with("he")
        || lower_loc.starts_with("hi");

    if !is_auto && !(needs_non_latin && trimmed.eq_ignore_ascii_case("dejavu sans")) {
        return trimmed.to_string();
    }

    let candidates: &[&str] = if lower_loc.starts_with("ja") {
        &[
            "Noto Sans CJK JP",
            "Hiragino Sans",
            "Yu Gothic",
            "Meiryo",
            "IPAPGothic",
            "WenQuanYi Zen Hei",
        ]
    } else if lower_loc.starts_with("ko") {
        &[
            "Noto Sans CJK KR",
            "Apple SD Gothic Neo",
            "Malgun Gothic",
            "NanumGothic",
            "UnDotum",
        ]
    } else if lower_loc.starts_with("zh-hant")
        || lower_loc.starts_with("zh-tw")
        || lower_loc.starts_with("zh-hk")
    {
        &[
            "Noto Sans CJK TC",
            "PingFang TC",
            "Microsoft JhengHei",
            "Noto Sans CJK HK",
            "WenQuanYi Zen Hei",
        ]
    } else if lower_loc.starts_with("zh") {
        &[
            "Noto Sans CJK SC",
            "PingFang SC",
            "Microsoft YaHei",
            "WenQuanYi Zen Hei",
            "Noto Sans CJK JP",
        ]
    } else if lower_loc.starts_with("th") {
        &["Noto Sans Thai", "Thonburi", "Tahoma", "Loma", "FreeSans"]
    } else if lower_loc.starts_with("ar") || lower_loc.starts_with("he") {
        &[
            "Noto Sans Arabic",
            "Geeza Pro",
            "Segoe UI",
            "DejaVu Sans",
            "FreeSans",
        ]
    } else if lower_loc.starts_with("hi") {
        &[
            "Noto Sans Devanagari",
            "Kohinoor Devanagari",
            "Nirmala UI",
            "Lohit Devanagari",
            "FreeSans",
        ]
    } else {
        &["DejaVu Sans", "Liberation Sans", "Noto Sans"]
    };

    let db = font_system.db();
    for cand in candidates {
        if db.faces().any(|face| {
            face.families
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(cand))
        }) {
            return (*cand).to_string();
        }
    }

    "Sans-Serif".to_string()
}
