use eframe::egui::{self, Color32, FontId, Stroke, TextStyle};
// Palette of the window: warm paper, ink, and four markers.
pub const CREAM: Color32 = Color32::from_rgb(251, 244, 228);
pub const PAPER: Color32 = Color32::from_rgb(255, 253, 247);
pub const GREEN: Color32 = Color32::from_rgb(122, 193, 50);
pub const YELLOW: Color32 = Color32::from_rgb(220, 216, 0);
pub const BLUE: Color32 = Color32::from_rgb(49, 171, 222);
pub const CORAL: Color32 = Color32::from_rgb(255, 138, 101);
pub const INK: Color32 = Color32::from_rgb(35, 35, 35);
// Roles; components use these rather than new color literals.
pub const CANVAS: Color32 = CREAM;
pub const BODY: Color32 = Color32::from_rgb(61, 60, 56);
pub const MUTED: Color32 = Color32::from_rgb(99, 96, 88);
pub const BORDER: Color32 = Color32::from_rgb(176, 168, 148);
pub const FOCUS: Color32 = Color32::from_rgb(0, 101, 153);
pub const ERROR: Color32 = Color32::from_rgb(169, 31, 49);
pub const BUTTON_HEIGHT: f32 = 44.0;

/// The hand-lettered face: titles, buttons, and short labels. Long text stays in Inter.
pub fn hand(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("hand".into()))
}
pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let inter = egui::FontData::from_static(include_bytes!("../../../assets/fonts/Inter.ttf"));
    let shantell =
        egui::FontData::from_static(include_bytes!("../../../assets/fonts/ShantellSans.ttf"))
            .tweak(egui::FontTweak {
                coords: egui::epaint::text::VariationCoords::new([(b"wght", 650.0)]),
                ..Default::default()
            });
    fonts
        .font_data
        .insert("Inter".into(), std::sync::Arc::new(inter));
    fonts
        .font_data
        .insert("Shantell Sans".into(), std::sync::Arc::new(shantell));
    let korean = egui::FontData::from_static(include_bytes!(
        "../../../assets/fonts/NotoSansKR.ttf"
    ))
    .tweak(egui::FontTweak {
        coords: egui::epaint::text::VariationCoords::new([(b"wght", 400.0)]),
        ..Default::default()
    });
    fonts
        .font_data
        .insert("Noto Sans KR".into(), std::sync::Arc::new(korean));
    fonts.font_data.insert(
        "Noto Emoji".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../../assets/fonts/NotoEmoji.ttf"
        ))),
    );
    // Chinese and Japanese; Hangul stays with Noto Sans KR.
    fonts.font_data.insert(
        "Noto Sans SC".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../../assets/fonts/NotoSansSC-subset.ttf"
        ))),
    );
    let fallback = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    fallback.insert(0, "Noto Sans KR".into());
    fallback.insert(0, "Noto Sans SC".into());
    fallback.insert(0, "Noto Emoji".into());
    fallback.insert(0, "Inter".into());
    let mut hand_fonts = fallback.clone();
    hand_fonts.insert(0, "Shantell Sans".into());
    fonts
        .families
        .insert(egui::FontFamily::Name("hand".into()), hand_fonts);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Light);
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = CANVAS;
    visuals.window_fill = PAPER;
    visuals.window_shadow = egui::Shadow {
        offset: [6, 6],
        blur: 0,
        spread: 0,
        color: INK,
    };
    visuals.window_stroke = Stroke::new(1.8, INK);
    visuals.extreme_bg_color = PAPER;
    visuals.text_edit_bg_color = Some(PAPER);
    visuals.override_text_color = Some(INK);
    visuals.weak_text_color = Some(MUTED);
    visuals.selection.bg_fill = YELLOW;
    visuals.selection.stroke = Stroke::new(1.0, INK);
    visuals.hyperlink_color = FOCUS;
    visuals.error_fg_color = ERROR;
    visuals.window_corner_radius = 12.into();
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
        &mut visuals.widgets.noninteractive,
    ] {
        widget.corner_radius = 8.into();
        widget.bg_fill = PAPER;
        widget.weak_bg_fill = PAPER;
        widget.bg_stroke = Stroke::new(1.5, INK);
        widget.fg_stroke = Stroke::new(1.0, INK);
        widget.expansion = 0.0;
    }
    visuals.widgets.active.bg_fill = YELLOW;
    visuals.widgets.active.weak_bg_fill = YELLOW;
    visuals.widgets.active.bg_stroke = Stroke::new(2.5, INK);
    ctx.set_visuals(visuals);
    ctx.global_style_mut(|style| {
        style.wrap_mode = Some(egui::TextWrapMode::Wrap);
        style.spacing.item_spacing = egui::vec2(12.0, 8.0);
        style.spacing.button_padding = egui::vec2(16.0, 10.0);
        style.spacing.interact_size = egui::vec2(44.0, 40.0);
        for (style_name, size) in [
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Small, 12.0),
            (TextStyle::Heading, 30.0),
        ] {
            style
                .text_styles
                .insert(style_name, FontId::proportional(size));
        }
        style.text_styles.insert(TextStyle::Heading, hand(30.0));
        style.text_styles.insert(TextStyle::Button, hand(14.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(15.0));
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Light));
}
pub fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!(
        "../../../assets/icons/telegram-my-id-128.png"
    ))
    .expect("bundled icon must decode")
}
