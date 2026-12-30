pub mod language;

use std::sync::Arc;

use eframe::egui::{FontData, FontDefinitions, FontFamily};

pub const NOTO_REGULAR: &[u8] = include_bytes!("../../resources/fonts/NotoSansCJKsc-Regular.otf");
pub const NOTO_BOLD: &[u8] = include_bytes!("../../resources/fonts/NotoSansCJKsc-Bold.otf");

pub fn bold_family() -> FontFamily {
    FontFamily::Name("NotoBold".into())
}

/// Both weights are embedded in the executable, so the UI remains readable on
/// Windows installations that do not include the Microsoft YaHei font.
pub fn install_fonts(ctx: &eframe::egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "noto_sc_regular".to_owned(),
        Arc::new(FontData::from_static(NOTO_REGULAR)),
    );
    fonts.font_data.insert(
        "noto_sc_bold".to_owned(),
        Arc::new(FontData::from_static(NOTO_BOLD)),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "noto_sc_regular".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push("noto_sc_regular".to_owned());
    fonts.families.insert(
        bold_family(),
        vec!["noto_sc_bold".to_owned(), "noto_sc_regular".to_owned()],
    );
    ctx.set_fonts(fonts);
}
