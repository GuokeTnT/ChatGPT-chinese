use eframe::egui::{
    self, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Shadow,
    Stroke, TextStyle, Ui,
};

use crate::localization::bold_family;

// Apple-like monochrome palette: one near-black ink, white surfaces and a
// small neutral gray ramp. No hue accents are used anywhere in the UI.
pub const NAVY: Color32 = Color32::from_rgb(255, 255, 255);
pub const NAVY_SOFT: Color32 = Color32::from_rgb(242, 242, 247);
pub const NAVY_LINE: Color32 = Color32::from_rgb(229, 229, 234);
pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(81, 81, 84);
pub const BG: Color32 = Color32::from_rgb(245, 245, 247);
pub const CARD: Color32 = Color32::from_rgb(255, 255, 255);
pub const SOFT: Color32 = Color32::from_rgb(242, 242, 247);
pub const BORDER: Color32 = Color32::from_rgb(210, 210, 215);
pub const TEXT: Color32 = Color32::from_rgb(29, 29, 31);
pub const MUTED: Color32 = Color32::from_rgb(81, 81, 84);
pub const FAINT: Color32 = Color32::from_rgb(110, 110, 115);
pub const ACCENT: Color32 = Color32::from_rgb(29, 29, 31);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(0, 0, 0);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(242, 242, 247);
pub const MINT: Color32 = Color32::from_rgb(29, 29, 31);
pub const SUCCESS: Color32 = Color32::from_rgb(29, 29, 31);
pub const SUCCESS_SOFT: Color32 = Color32::from_rgb(242, 242, 247);
pub const WARN: Color32 = Color32::from_rgb(58, 58, 60);
pub const WARN_SOFT: Color32 = Color32::from_rgb(242, 242, 247);
pub const DANGER: Color32 = Color32::from_rgb(29, 29, 31);
pub const DANGER_SOFT: Color32 = Color32::from_rgb(232, 232, 237);

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn bold_text(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text.into()).font(bold(size))
}

pub fn regular_text(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text.into()).font(regular(size))
}

pub fn apply(ctx: &egui::Context) {
    super::localization::install_fonts(ctx);
    let mut style = ctx.style().as_ref().clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.window_margin = Margin::same(22);
    style.spacing.menu_margin = Margin::same(10);
    style.spacing.scroll.bar_width = 7.0;
    style.text_styles.insert(TextStyle::Body, regular(14.0));
    style.text_styles.insert(TextStyle::Button, regular(14.0));
    style.text_styles.insert(TextStyle::Small, regular(12.0));
    style.text_styles.insert(TextStyle::Heading, bold(28.0));
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Monospace),
    );

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.extreme_bg_color = SOFT;
    visuals.faint_bg_color = BG;
    visuals.override_text_color = Some(TEXT);
    // Placeholder ("hint") text uses weak_text_color(). Half of the default
    // 60% alpha keeps hints readable at 30% while clearly distinct from input.
    visuals.weak_text_color = Some(TEXT.gamma_multiply(0.30));
    // Light-gray text selection keeps black text readable; the focused
    // input border uses the selection stroke, so it must be dark, not white.
    visuals.selection.bg_fill = Color32::from_rgb(209, 209, 214);
    visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.bg_fill = SOFT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    // Icons and solid scrollbar thumbs use the inactive fg stroke; a muted
    // blue-gray keeps rounded scrollbar handles clearly visible on SOFT.
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, MUTED);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(232, 232, 237);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(134, 134, 139));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.bg_fill = Color32::from_rgb(224, 224, 229);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.open.bg_fill = ACCENT_SOFT;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, BORDER);
    // Rounded inputs, checkboxes, combo boxes and scrollbar thumbs.
    let corner = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = corner;
    visuals.widgets.inactive.corner_radius = corner;
    visuals.widgets.hovered.corner_radius = corner;
    visuals.widgets.active.corner_radius = corner;
    visuals.widgets.open.corner_radius = corner;
    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(24))
        .shadow(Shadow {
            offset: [0, 1],
            blur: 10,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 10),
        })
}

pub fn flat_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(20))
}

pub fn primary_button(label: &str) -> Button<'static> {
    Button::new(
        RichText::new(label.to_owned())
            .font(bold(14.0))
            .color(Color32::WHITE),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(10))
}

pub fn secondary_button(label: &str) -> Button<'static> {
    Button::new(
        RichText::new(label.to_owned())
            .font(regular(13.5))
            .color(TEXT),
    )
    .fill(CARD)
    .stroke(Stroke::new(1.0_f32, BORDER))
    .corner_radius(CornerRadius::same(10))
}

/// Compact pill-style action used for the top-right toolbar buttons
/// ("重新检测", "刷新统计", "重启 ChatGPT").
pub fn toolbar_button(label: &str) -> Button<'static> {
    Button::new(RichText::new(label.to_owned()).font(bold(13.0)).color(TEXT))
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(18))
        .min_size(egui::vec2(104.0, 36.0))
}

pub fn text_button(label: &str, color: Color32) -> Button<'static> {
    Button::new(
        RichText::new(label.to_owned())
            .font(bold(13.5))
            .color(color),
    )
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(8))
    .min_size(egui::vec2(0.0, 36.0))
}

pub fn pill(ui: &mut Ui, text: &str, fill: Color32, foreground: Color32) {
    Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(bold(11.5)).color(foreground));
        });
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(bold(11.5))
            .color(MUTED)
            .extra_letter_spacing(0.6),
    );
}

pub fn h_gap(ui: &mut Ui, width: f32) {
    ui.add_space(width);
}
