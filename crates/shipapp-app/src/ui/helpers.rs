use gpui_kit::component::button::Button;
use gpui_kit::component::color_picker::{ColorPickerState, ColorSelect};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt};
use gpui_kit::{
    Action, AnyElement, App, ClipboardItem, Div, ElementId, Entity, ExternalPaths, FontWeight,
    Hsla, InteractiveElement, IntoElement, ParentElement, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Svg, Window, div, prelude::FluentBuilder, px, rgb, rgba,
    svg,
};
use shipapp_core::{BannerLayout, DesignTemplate, HexColor, SlideLayout, UiLang};

// ---------------------------------------------------------------------------
// Color conversions & curated studio palette
// ---------------------------------------------------------------------------

pub fn hex_to_hsla(c: HexColor) -> Hsla {
    let rgba_col = Rgba {
        r: c.r as f32 / 255.0,
        g: c.g as f32 / 255.0,
        b: c.b as f32 / 255.0,
        a: c.a as f32 / 255.0,
    };
    rgba_col.into()
}

pub fn hsla_to_hex(h: Hsla) -> HexColor {
    let r = h.to_rgb();
    HexColor {
        r: (r.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        g: (r.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        b: (r.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        a: (r.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    }
}

pub fn studio_featured_colors() -> Vec<Hsla> {
    [
        HexColor::rgb(13, 12, 34),
        HexColor::rgb(15, 23, 42),
        HexColor::rgb(124, 58, 237),
        HexColor::rgb(139, 92, 246),
        HexColor::rgb(37, 99, 235),
        HexColor::rgb(14, 165, 233),
        HexColor::rgb(6, 182, 212),
        HexColor::rgb(16, 185, 129),
        HexColor::rgb(6, 78, 59),
        HexColor::rgb(245, 158, 11),
        HexColor::rgb(249, 115, 22),
        HexColor::rgb(244, 63, 94),
        HexColor::rgb(255, 255, 255),
        HexColor::rgb(226, 232, 240),
        HexColor::rgb(71, 85, 105),
        HexColor::rgb(248, 250, 252),
    ]
    .into_iter()
    .map(hex_to_hsla)
    .collect()
}

// ---------------------------------------------------------------------------
// Surface tokens
// ---------------------------------------------------------------------------

pub fn canvas_well_bg(dark_mode: bool) -> Hsla {
    if dark_mode {
        rgb(0x090b12).into()
    } else {
        rgb(0xe8ecf4).into()
    }
}

pub fn hud_bg(dark_mode: bool) -> Hsla {
    if dark_mode {
        rgba(0x131622ee).into()
    } else {
        rgba(0xffffffea).into()
    }
}

pub fn accent_violet() -> Hsla {
    rgb(0x7c3aed).into()
}

pub fn accent_violet_soft(dark_mode: bool) -> Hsla {
    if dark_mode {
        rgba(0x7c3aed33).into()
    } else {
        rgba(0x7c3aed1a).into()
    }
}

pub fn accent_violet_text(dark_mode: bool) -> Hsla {
    if dark_mode {
        rgb(0xc4b5fd).into()
    } else {
        rgb(0x6d28d9).into()
    }
}

// ---------------------------------------------------------------------------
// Tooltips & Icons
// ---------------------------------------------------------------------------

pub fn ui_icon(path: &'static str, size_px: f32, color: Hsla) -> Svg {
    svg()
        .path(path)
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

pub fn tooltip_builder(
    label: impl Into<SharedString>,
    action: Option<Box<dyn Action>>,
) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView + 'static {
    let text = label.into();
    move |window, cx| {
        let mut tip = Tooltip::new(text.clone());
        if let Some(ref act) = action {
            tip = tip.action(act.as_ref(), Some("ShipApp"));
        }
        tip.build(window, cx)
    }
}

pub fn accent_color_badge() -> impl IntoElement {
    div()
        .size(px(28.0))
        .rounded_lg()
        .bg(accent_violet())
        .border_1()
        .border_color(rgba(0xa78bfa66))
        .flex()
        .items_center()
        .justify_center()
        .shadow_sm()
        .child(ui_icon("icons/sparkles.svg", 15.0, rgb(0xffffff).into()))
}

// ---------------------------------------------------------------------------
// Cards, Section Headers & Badges
// ---------------------------------------------------------------------------

pub fn section_card(cx: &App) -> Div {
    let t = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .p_3()
        .rounded_xl()
        .border_1()
        .border_color(t.border)
        .bg(t.secondary.opacity(0.28))
}

pub fn section_header(
    icon_path: &'static str,
    title: impl Into<SharedString>,
    cx: &App,
) -> Div {
    let t = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .child(ui_icon(icon_path, 12.0, t.muted_foreground))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.muted_foreground)
                .child(title.into()),
        )
}

pub fn field_label(label: impl Into<SharedString>, cx: &App) -> Div {
    let t = cx.theme();
    div()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(label.into())
}

pub fn badge_tag(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    div()
        .px_1p5()
        .py(px(2.0))
        .rounded_sm()
        .bg(bg)
        .text_color(fg)
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub fn stat_pill(label: &'static str, value: String, fg: Hsla, bg: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .py(px(3.0))
        .rounded_md()
        .bg(bg)
        .text_size(px(11.0))
        .child(div().font_weight(FontWeight::BOLD).text_color(fg).child(value))
        .child(div().text_color(fg.opacity(0.88)).child(label))
}

// ---------------------------------------------------------------------------
// Buttons, Chips & Color Picker Row
// ---------------------------------------------------------------------------

pub fn pill_chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    div()
        .id(id.into())
        .cursor_pointer()
        .px_2p5()
        .py_1()
        .rounded_md()
        .border_1()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .border_color(if active { accent_violet() } else { t.border })
        .bg(if active {
            accent_violet_soft(dark_mode)
        } else {
            t.secondary.opacity(0.45)
        })
        .text_color(if active {
            accent_violet_text(dark_mode)
        } else {
            t.foreground
        })
        .hover(|s| {
            s.bg(if active {
                accent_violet_soft(dark_mode).opacity(1.3)
            } else {
                t.secondary
            })
        })
        .child(label.into())
}

pub fn seg_item(
    id: impl Into<ElementId>,
    icon_path: Option<&'static str>,
    label: impl Into<SharedString>,
    active: bool,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let fg = if active {
        if dark_mode {
            rgb(0xffffff).into()
        } else {
            rgb(0x0f172a).into()
        }
    } else {
        t.muted_foreground
    };
    let bg_col: Hsla = if active {
        if dark_mode {
            rgba(0x7c3aed45).into()
        } else {
            rgb(0xffffff).into()
        }
    } else {
        rgba(0x00000000).into()
    };
    div()
        .id(id.into())
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .px_2p5()
        .py_1()
        .rounded_md()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .bg(bg_col)
        .when(active, |d| {
            d.border_1()
                .border_color(if dark_mode {
                    rgba(0x8b5cf680).into()
                } else {
                    t.border
                })
                .shadow_sm()
        })
        .text_color(fg)
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(t.secondary.opacity(0.65)).text_color(t.foreground)
            }
        })
        .when_some(icon_path, |d, path| d.child(ui_icon(path, 13.0, fg)))
        .child(label.into())
}

pub fn action_chip(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    label: impl Into<SharedString>,
    primary: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let fg: Hsla = if primary {
        rgb(0xffffff).into()
    } else {
        t.foreground
    };
    div()
        .id(id.into())
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .px_2p5()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(if primary {
            accent_violet()
        } else {
            t.border
        })
        .bg(if primary {
            accent_violet()
        } else {
            t.secondary.opacity(0.55)
        })
        .hover(|s| {
            s.bg(if primary {
                rgb(0x6d28d9).into()
            } else {
                t.secondary
            })
        })
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(ui_icon(icon_path, 13.0, fg))
        .child(label.into())
}

#[allow(clippy::too_many_arguments)]
pub fn toolbar_icon_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    active: bool,
    disabled: bool,
    tip: impl Into<SharedString>,
    action: Option<Box<dyn Action>>,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let fg = if active {
        accent_violet_text(dark_mode)
    } else {
        t.foreground
    };
    div()
        .id(id.into())
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(if active {
            accent_violet()
        } else {
            rgba(0x00000000).into()
        })
        .bg(if active {
            accent_violet_soft(dark_mode)
        } else {
            rgba(0x00000000).into()
        })
        .when(disabled, |d| d.opacity(0.35))
        .when(!disabled, |d| {
            d.cursor_pointer()
                .hover(|s| s.bg(t.secondary).border_color(t.border))
        })
        .tooltip(tooltip_builder(tip, action))
        .child(ui_icon(icon_path, 14.0, fg))
}

pub fn icon_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    danger: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let fg: Hsla = if danger {
        rgb(0xf87171).into()
    } else {
        t.muted_foreground
    };
    div()
        .id(id.into())
        .cursor_pointer()
        .size(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .border_1()
        .border_color(rgba(0x00000000))
        .hover(|s| {
            s.border_color(if danger {
                rgba(0xef444455).into()
            } else {
                t.border
            })
            .bg(if danger {
                rgba(0xef444424).into()
            } else {
                t.secondary
            })
        })
        .child(ui_icon(icon_path, 12.0, fg))
}

pub fn color_picker_row(
    label: impl Into<SharedString>,
    picker: &Entity<ColorPickerState>,
    cx: &App,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(field_label(label, cx))
        .child(
            div().w(px(132.0)).child(
                ColorSelect::new(picker)
                    .small()
                    .featured_colors(studio_featured_colors()),
            ),
        )
}

// ---------------------------------------------------------------------------
// Drag-and-Drop Card
// ---------------------------------------------------------------------------

pub fn drop_zone_card(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    has_file: bool,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    div()
        .id(id.into())
        .cursor_pointer()
        .flex()
        .items_center()
        .gap_2p5()
        .p_2p5()
        .rounded_lg()
        .border_1()
        .when(!has_file, |d| d.border_dashed())
        .border_color(if has_file {
            rgba(0x10b98166).into()
        } else {
            t.border
        })
        .bg(if has_file {
            rgba(0x10b98114).into()
        } else {
            t.secondary.opacity(0.25)
        })
        .hover(|s| {
            s.border_color(accent_violet())
                .bg(accent_violet_soft(dark_mode))
        })
        .drag_over::<ExternalPaths>(move |s, _, _, _| {
            s.border_2()
                .border_color(rgb(0x8b5cf6))
                .bg(rgba(0x7c3aed33))
        })
        .child(
            div()
                .size(px(32.0))
                .flex_shrink_0()
                .rounded_md()
                .bg(if has_file {
                    rgba(0x10b98128).into()
                } else {
                    t.secondary
                })
                .flex()
                .items_center()
                .justify_center()
                .child(ui_icon(
                    icon_path,
                    15.0,
                    if has_file {
                        rgb(0x34d399).into()
                    } else {
                        t.muted_foreground
                    },
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(t.muted_foreground)
                        .truncate()
                        .child(subtitle.into()),
                ),
        )
}

// ---------------------------------------------------------------------------
// Visual Schematic Layout Pickers
// ---------------------------------------------------------------------------

pub fn visual_slide_layout_card(
    id: impl Into<ElementId>,
    layout: SlideLayout,
    label: &'static str,
    active: bool,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let line_col = if active {
        accent_violet_text(dark_mode)
    } else {
        t.muted_foreground.opacity(0.75)
    };
    let phone_bg = if active {
        accent_violet().opacity(0.85)
    } else {
        t.secondary
    };
    let phone_border = if active {
        rgb(0xc4b5fd).into()
    } else {
        t.border
    };

    let bars = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(div().w(px(22.0)).h(px(3.0)).rounded_full().bg(line_col))
        .child(
            div()
                .w(px(15.0))
                .h(px(2.0))
                .rounded_full()
                .bg(line_col.opacity(0.6)),
        );

    let phone = |h_px: f32| {
        div()
            .w(px(18.0))
            .h(px(h_px))
            .rounded(px(4.0))
            .border_1()
            .border_color(phone_border)
            .bg(phone_bg)
            .flex()
            .justify_center()
            .pt(px(2.0))
            .child(div().w(px(6.0)).h(px(2.0)).rounded_full().bg(rgba(0x00000066)))
    };

    let schematic = match layout {
        SlideLayout::TextTop => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .pt(px(5.0))
            .size_full()
            .child(bars)
            .child(phone(24.0)),
        SlideLayout::TextBottom => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .pb(px(5.0))
            .size_full()
            .child(phone(24.0))
            .child(bars),
        SlideLayout::DeviceOnly => div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .child(phone(32.0)),
        SlideLayout::TiltedLeft => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .pt(px(5.0))
            .size_full()
            .child(bars)
            .child(div().pr(px(6.0)).child(phone(22.0))),
        SlideLayout::TiltedRight => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .pt(px(5.0))
            .size_full()
            .child(bars)
            .child(div().pl(px(6.0)).child(phone(22.0))),
        SlideLayout::SplitLeft => div()
            .flex()
            .flex_col()
            .items_start()
            .justify_between()
            .pt(px(5.0))
            .px(px(3.0))
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(div().w(px(18.0)).h(px(3.0)).rounded_full().bg(line_col))
                    .child(
                        div()
                            .w(px(12.0))
                            .h(px(2.0))
                            .rounded_full()
                            .bg(line_col.opacity(0.6)),
                    ),
            )
            .child(div().self_end().child(phone(21.0))),
        SlideLayout::SplitRight => div()
            .flex()
            .flex_col()
            .items_end()
            .justify_between()
            .pt(px(5.0))
            .px(px(3.0))
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(2.0))
                    .child(div().w(px(18.0)).h(px(3.0)).rounded_full().bg(line_col))
                    .child(
                        div()
                            .w(px(12.0))
                            .h(px(2.0))
                            .rounded_full()
                            .bg(line_col.opacity(0.6)),
                    ),
            )
            .child(div().self_start().child(phone(21.0))),
        SlideLayout::HeroPeek => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .pt(px(5.0))
            .size_full()
            .child(bars)
            .child(
                div()
                    .w(px(24.0))
                    .h(px(22.0))
                    .rounded_t(px(5.0))
                    .border_t_1()
                    .border_l_1()
                    .border_r_1()
                    .border_color(phone_border)
                    .bg(phone_bg),
            ),
    };

    div()
        .id(id.into())
        .cursor_pointer()
        .w(px(58.0))
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .p_1p5()
        .rounded_lg()
        .border_1()
        .border_color(if active { accent_violet() } else { t.border })
        .bg(if active {
            accent_violet_soft(dark_mode)
        } else {
            t.secondary.opacity(0.24)
        })
        .hover(|s| s.border_color(accent_violet()))
        .child(
            div()
                .w(px(36.0))
                .h(px(44.0))
                .rounded_md()
                .overflow_hidden()
                .border_1()
                .border_color(t.border)
                .bg(canvas_well_bg(dark_mode))
                .child(schematic),
        )
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if active {
                    accent_violet_text(dark_mode)
                } else {
                    t.muted_foreground
                })
                .truncate()
                .child(label),
        )
}

pub fn visual_banner_layout_card(
    id: impl Into<ElementId>,
    layout: BannerLayout,
    label: &'static str,
    active: bool,
    dark_mode: bool,
    cx: &App,
) -> Stateful<Div> {
    let t = cx.theme();
    let line_col = if active {
        accent_violet_text(dark_mode)
    } else {
        t.muted_foreground.opacity(0.75)
    };
    let phone_bg = if active {
        accent_violet().opacity(0.85)
    } else {
        t.secondary
    };

    let text_lines = |centered: bool| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.5))
            .when(centered, |d| d.items_center())
            .child(div().w(px(10.0)).h(px(10.0)).rounded(px(3.0)).bg(phone_bg))
            .child(div().w(px(34.0)).h(px(3.0)).rounded_full().bg(line_col))
            .child(
                div()
                    .w(px(24.0))
                    .h(px(2.0))
                    .rounded_full()
                    .bg(line_col.opacity(0.6)),
            )
    };

    let mini_phone = div()
        .w(px(16.0))
        .h(px(28.0))
        .rounded(px(3.0))
        .border_1()
        .border_color(if active {
            rgb(0xc4b5fd).into()
        } else {
            t.border
        })
        .bg(phone_bg);

    let schematic = match layout {
        BannerLayout::IconLeftPhoneRight => div()
            .size_full()
            .px_2()
            .flex()
            .items_center()
            .justify_between()
            .child(text_lines(false))
            .child(mini_phone),
        BannerLayout::CenteredMinimal => div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(text_lines(true)),
        BannerLayout::PhoneLeftTextRight => div()
            .size_full()
            .px_2()
            .flex()
            .items_center()
            .justify_between()
            .child(mini_phone)
            .child(text_lines(false)),
    };

    div()
        .id(id.into())
        .cursor_pointer()
        .flex_1()
        .min_w(px(90.0))
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .p_1p5()
        .rounded_lg()
        .border_1()
        .border_color(if active { accent_violet() } else { t.border })
        .bg(if active {
            accent_violet_soft(dark_mode)
        } else {
            t.secondary.opacity(0.24)
        })
        .hover(|s| s.border_color(accent_violet()))
        .child(
            div()
                .w_full()
                .h(px(38.0))
                .rounded_md()
                .border_1()
                .border_color(t.border)
                .bg(canvas_well_bg(dark_mode))
                .overflow_hidden()
                .child(schematic),
        )
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if active {
                    accent_violet_text(dark_mode)
                } else {
                    t.muted_foreground
                })
                .truncate()
                .child(label),
        )
}

pub fn template_mini_preview(
    tpl: &DesignTemplate,
    height_px: f32,
    lang: UiLang,
    cx: &App,
) -> Div {
    let t = cx.theme();
    let is_light = tpl.is_light();
    let compact = height_px < 80.0;
    let headline_col = hex_to_hsla(tpl.headline_color);
    let accent_col = hex_to_hsla(tpl.accent);
    let phone_bg: Hsla = if is_light {
        rgb(0x1e293b).into()
    } else {
        rgba(0x0b0f1dcc).into()
    };
    let phone_border: Hsla = if is_light {
        rgba(0x0f172a55).into()
    } else {
        rgba(0xffffff44).into()
    };
    let w_bar = if compact { 32.0 } else { 58.0 };
    let h_bar = if compact { 3.0 } else { 5.0 };
    let phone_w = if compact { 24.0 } else { 44.0 };
    let phone_h = if compact { 30.0 } else { 60.0 };

    let mini_text = |align_left: bool, align_right: bool| {
        div()
            .flex()
            .flex_col()
            .gap(px(if compact { 2.0 } else { 3.5 }))
            .when(!align_left && !align_right, |d| d.items_center())
            .when(align_left, |d| d.items_start())
            .when(align_right, |d| d.items_end())
            .child(
                div()
                    .w(px(w_bar * 0.48))
                    .h(px(if compact { 3.0 } else { 6.0 }))
                    .rounded_full()
                    .bg(accent_col.opacity(0.85)),
            )
            .child(
                div()
                    .w(px(w_bar))
                    .h(px(h_bar))
                    .rounded_full()
                    .bg(headline_col.opacity(0.95)),
            )
            .child(
                div()
                    .w(px(w_bar * 0.72))
                    .h(px(h_bar * 0.65))
                    .rounded_full()
                    .bg(headline_col.opacity(0.55)),
            )
    };

    let mini_phone = |h_mult: f32| {
        div()
            .w(px(phone_w))
            .h(px(phone_h * h_mult))
            .rounded(px(if compact { 4.0 } else { 7.0 }))
            .border_1()
            .border_color(phone_border)
            .bg(phone_bg)
            .flex()
            .flex_col()
            .items_center()
            .pt(px(if compact { 2.5 } else { 4.0 }))
            .gap(px(if compact { 2.0 } else { 3.5 }))
            .child(
                div()
                    .w(px(phone_w * 0.34))
                    .h(px(if compact { 2.0 } else { 3.5 }))
                    .rounded_full()
                    .bg(rgba(0x00000099)),
            )
            .child(
                div()
                    .w(px(phone_w * 0.74))
                    .h(px(if compact { 6.0 } else { 14.0 }))
                    .rounded(px(2.0))
                    .bg(accent_col.opacity(0.45)),
            )
    };

    let body = match tpl.layout {
        SlideLayout::TextBottom => div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .py(px(if compact { 4.0 } else { 8.0 }))
            .child(mini_phone(0.88))
            .child(mini_text(false, false)),
        SlideLayout::DeviceOnly => div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(mini_phone(1.15)),
        SlideLayout::SplitLeft => div()
            .size_full()
            .px(px(if compact { 6.0 } else { 12.0 }))
            .pt(px(if compact { 5.0 } else { 10.0 }))
            .flex()
            .flex_col()
            .justify_between()
            .child(mini_text(true, false))
            .child(div().self_end().child(mini_phone(0.86))),
        SlideLayout::SplitRight => div()
            .size_full()
            .px(px(if compact { 6.0 } else { 12.0 }))
            .pt(px(if compact { 5.0 } else { 10.0 }))
            .flex()
            .flex_col()
            .justify_between()
            .child(mini_text(false, true))
            .child(div().self_start().child(mini_phone(0.86))),
        SlideLayout::HeroPeek => div()
            .size_full()
            .pt(px(if compact { 5.0 } else { 10.0 }))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .child(mini_text(false, false))
            .child(
                div()
                    .w(px(phone_w * 1.18))
                    .h(px(phone_h * 0.90))
                    .rounded_t(px(if compact { 5.0 } else { 9.0 }))
                    .border_t_1()
                    .border_l_1()
                    .border_r_1()
                    .border_color(phone_border)
                    .bg(phone_bg)
                    .flex()
                    .justify_center()
                    .pt(px(if compact { 3.0 } else { 5.0 }))
                    .child(
                        div()
                            .w(px(phone_w * 0.40))
                            .h(px(if compact { 2.5 } else { 4.0 }))
                            .rounded_full()
                            .bg(rgba(0x00000099)),
                    ),
            ),
        SlideLayout::TiltedLeft => div()
            .size_full()
            .pt(px(if compact { 5.0 } else { 9.0 }))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .child(mini_text(false, false))
            .child(div().pr(px(if compact { 10.0 } else { 18.0 })).child(mini_phone(0.88))),
        SlideLayout::TiltedRight => div()
            .size_full()
            .pt(px(if compact { 5.0 } else { 9.0 }))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .child(mini_text(false, false))
            .child(div().pl(px(if compact { 10.0 } else { 18.0 })).child(mini_phone(0.88))),
        SlideLayout::TextTop => div()
            .size_full()
            .pt(px(if compact { 5.0 } else { 9.0 }))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .child(mini_text(false, false))
            .child(mini_phone(0.88)),
    };

    let overlay_count = tpl.overlays.len();
    div()
        .relative()
        .w_full()
        .h(px(height_px))
        .rounded_lg()
        .overflow_hidden()
        .border_1()
        .border_color(t.border)
        .bg(rgb(tpl.swatch_start.to_u32()))
        // Secondary color band + accent stripe for rich swatch clarity
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(height_px * 0.48))
                .bg(hex_to_hsla(tpl.swatch_end).opacity(0.68)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(if compact { 4.0 } else { 6.0 }))
                .bg(accent_col),
        )
        .child(div().relative().size_full().child(body))
        .when(overlay_count > 0 && !compact, |d| {
            d.child(
                div()
                    .absolute()
                    .top_1()
                    .left_1()
                    .px_1p5()
                    .py(px(1.0))
                    .rounded_sm()
                    .bg(rgba(0x00000088))
                    .text_color(rgb(0xfef3c7))
                    .text_size(px(9.0))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("+{overlay_count} {}", lang.pick("lớp", "ov"))),
            )
        })
        .when(!compact, |d| {
            d.child(
                div()
                    .absolute()
                    .top_1()
                    .right_2()
                    .px_1()
                    .py(px(1.0))
                    .rounded_sm()
                    .bg(if is_light {
                        rgba(0x0f172a28)
                    } else {
                        rgba(0xffffff28)
                    })
                    .text_color(if is_light {
                        rgb(0x0f172a)
                    } else {
                        rgb(0xffffff)
                    })
                    .text_size(px(8.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if is_light { "L" } else { "D" }),
            )
        })
}

/// Creates an error toast notification with a one-click "Copy Error" action button.
pub fn error_notification(message: impl Into<String>, lang: UiLang) -> Notification {
    let text = message.into();
    let copy_text = text.clone();
    let label = lang.pick("Copy lỗi", "Copy Error");
    let copied_msg = lang.pick("Đã sao chép nội dung lỗi", "Copied error to clipboard");
    Notification::error(text).action(move |_, _, cx| {
        let to_copy = copy_text.clone();
        Button::new("notif-copy-err")
            .outline()
            .xsmall()
            .label(label)
            .on_click(cx.listener(move |notif, _, window, cx| {
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(to_copy.clone()));
                window.push_notification(Notification::success(copied_msg), cx);
                notif.dismiss(window, cx);
            }))
    })
}

/// Compact button that copies an error string directly to the clipboard with feedback toast.
pub fn compact_copy_error_btn(id: impl Into<ElementId>, text: String, lang: UiLang) -> Button {
    let label = lang.pick("Copy lỗi", "Copy Error");
    let copied_msg = lang.pick("Đã sao chép nội dung lỗi", "Copied error to clipboard");
    Button::new(id)
        .outline()
        .xsmall()
        .label(label)
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            window.push_notification(Notification::success(copied_msg), cx);
        })
}

/// Styled red error banner displaying the message, a one-click "Copy Error" button, and an optional dismiss button.
pub fn error_banner(
    id_prefix: &'static str,
    message: impl Into<String>,
    lang: UiLang,
    dismiss_el: Option<AnyElement>,
) -> Div {
    let text = message.into();
    let copy_text = text.clone();
    div()
        .px_3()
        .py_2()
        .rounded_lg()
        .border_1()
        .border_color(rgba(0xef444466))
        .bg(rgba(0xef44441a))
        .flex()
        .items_start()
        .justify_between()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_start()
                .gap_2()
                .child(ui_icon("icons/triangle-alert.svg", 14.0, rgb(0xf87171).into()))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .text_color(rgb(0xfca5a5))
                        .child(text),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap_1p5()
                .child(compact_copy_error_btn(
                    format!("{id_prefix}-copy"),
                    copy_text,
                    lang,
                ))
                .when_some(dismiss_el, |r, el| r.child(el)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_hsla_roundtrip_preserves_colors() {
        for c in [
            HexColor::WHITE,
            HexColor::BLACK,
            HexColor::rgb(124, 58, 237),
            HexColor::rgb(14, 165, 233),
            HexColor::rgb(16, 185, 129),
            HexColor::rgb(249, 115, 22),
            HexColor::rgba(139, 92, 246, 120),
        ] {
            let back = hsla_to_hex(hex_to_hsla(c));
            assert!((c.r as i16 - back.r as i16).abs() <= 1, "r mismatch for {c:?} -> {back:?}");
            assert!((c.g as i16 - back.g as i16).abs() <= 1, "g mismatch for {c:?} -> {back:?}");
            assert!((c.b as i16 - back.b as i16).abs() <= 1, "b mismatch for {c:?} -> {back:?}");
            assert!((c.a as i16 - back.a as i16).abs() <= 1, "a mismatch for {c:?} -> {back:?}");
        }
    }
}
