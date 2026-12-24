//! Drawn look of the window: uneven ink outlines, hatched shadows, and small illustrations.
//! Every line comes from a fixed seed, so a frame never trembles unless a caller changes the seed.
use super::appearance::*;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Vec2,
    WidgetInfo, WidgetType, pos2, vec2,
};
use std::f32::consts::{PI, TAU};

/// One weight for every outline, icon, and doodle.
const PEN: f32 = 1.8;
const CORNER: f32 = 11.0;
const SHADOW: f32 = 6.0;

fn noise(seed: u32, index: u32) -> f32 {
    let mut value = seed
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(index.wrapping_mul(0x85EB_CA77));
    value ^= value >> 15;
    value = value.wrapping_mul(0x2C1B_3C6D);
    value ^= value >> 12;
    (value & 0xFFFF) as f32 / 32_767.5 - 1.0
}

/// Moves the points of a path a little, in long soft waves like a hand does.
fn by_hand(path: &[Pos2], closed: bool, amplitude: f32, seed: u32) -> Vec<Pos2> {
    const STEP: f32 = 7.0;
    const WAVE: usize = 5;
    let mut points = Vec::new();
    let count = path.len();
    let segments = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    for index in 0..segments {
        let (from, to) = (path[index], path[(index + 1) % count]);
        let steps = (from.distance(to) / STEP).ceil().max(1.0) as usize;
        points.extend((0..steps).map(|step| from.lerp(to, step as f32 / steps as f32)));
    }
    if !closed && let Some(last) = path.last() {
        points.push(*last);
    }
    let waves = (points.len() / WAVE).max(1);
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let place = index as f32 / WAVE as f32;
            let wave = place as usize;
            let part = place.fract();
            let soft = part * part * (3.0 - 2.0 * part);
            let shift = |axis: u32| {
                let at = |wave: usize| noise(seed.wrapping_add(axis), (wave % waves) as u32);
                egui::lerp(at(wave)..=at(wave + 1), soft) * amplitude
            };
            *point + vec2(shift(0), shift(7919))
        })
        .collect()
}

pub fn stroke(points: &[Pos2], width: f32, color: Color32, seed: u32) -> Shape {
    Shape::line(by_hand(points, false, 1.0, seed), Stroke::new(width, color))
}

fn closed(points: &[Pos2], amplitude: f32, color: Color32, seed: u32) -> Shape {
    Shape::closed_line(
        by_hand(points, true, amplitude, seed),
        Stroke::new(PEN, color),
    )
}

fn rounded(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let inner = rect.shrink(radius);
    [
        (inner.right_top(), -PI / 2.0),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), PI / 2.0),
        (inner.left_top(), PI),
    ]
    .into_iter()
    .flat_map(|(center, start)| {
        (0..=4)
            .map(move |step| center + radius * Vec2::angled(start + step as f32 / 4.0 * PI / 2.0))
    })
    .collect()
}

fn blob(center: Pos2, radius: Vec2) -> Vec<Pos2> {
    (0..28)
        .map(|step| center + Vec2::angled(step as f32 / 28.0 * TAU) * radius)
        .collect()
}

fn hatching(rect: Rect, color: Color32) -> impl Iterator<Item = Shape> {
    const GAP: f32 = 4.5;
    let (width, height) = (rect.width(), rect.height());
    (1..((width + height) / GAP) as usize).map(move |index| {
        let along = index as f32 * GAP;
        let top = if along <= width {
            pos2(rect.left() + along, rect.top())
        } else {
            pos2(rect.right(), rect.top() + along - width)
        };
        let bottom = if along <= height {
            pos2(rect.left(), rect.top() + along)
        } else {
            pos2(rect.left() + along - height, rect.bottom())
        };
        Shape::line_segment([top, bottom], Stroke::new(1.3, color))
    })
}

/// A sheet: hatched shadow, a colour printed slightly off the outline, and the outline itself.
#[derive(Clone, Copy)]
pub struct Sheet {
    pub fill: Color32,
    pub shadow: Color32,
    pub seed: u32,
}

impl Sheet {
    pub const fn new(fill: Color32, shadow: Color32, seed: u32) -> Self {
        Self { fill, shadow, seed }
    }

    fn shapes(self, rect: Rect, lift: f32, line: Color32) -> Shape {
        let mut shapes = Vec::new();
        if lift > 0.0 {
            shapes.extend(hatching(rect.translate(Vec2::splat(lift)), self.shadow));
        }
        shapes.push(Shape::rect_filled(
            rect,
            CornerRadius::same(CORNER as u8),
            self.fill,
        ));
        shapes.push(closed(&rounded(rect, CORNER), 1.3, line, self.seed));
        Shape::Vec(shapes)
    }

    /// Lays the content out first and then puts the sheet behind it.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        margin: i8,
        content: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Response {
        let background = ui.painter().add(Shape::Noop);
        let response = egui::Frame::new()
            .inner_margin(margin)
            .outer_margin(egui::Margin {
                left: 1,
                top: 1,
                right: SHADOW as i8 + 1,
                bottom: SHADOW as i8 + 1,
            })
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(0.0));
                content(ui);
            })
            .response;
        let rect = Rect::from_min_max(
            response.rect.min + Vec2::splat(1.0),
            response.rect.max - Vec2::splat(SHADOW + 1.0),
        );
        ui.painter().set(background, self.shapes(rect, SHADOW, INK));
        response.with_new_rect(rect)
    }
}

/// Button of the drawn interface. It presses into its own shadow.
pub struct Button<'a> {
    text: &'a str,
    font: FontId,
    fill: Color32,
    min_size: Vec2,
    enabled: bool,
    selected: Option<bool>,
}

impl<'a> Button<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            font: hand(17.0),
            fill: PAPER,
            min_size: vec2(0.0, BUTTON_HEIGHT),
            enabled: true,
            selected: None,
        }
    }
    pub fn fill(mut self, fill: Color32) -> Self {
        self.fill = fill;
        self
    }
    pub fn font(mut self, font: FontId) -> Self {
        self.font = font;
        self
    }
    pub fn min_size(mut self, size: Vec2) -> Self {
        self.min_size = size;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// A choice instead of an action: the selected one takes the colour.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let color = if self.enabled { INK } else { MUTED };
        let galley = ui
            .painter()
            .layout_no_wrap(self.text.to_owned(), self.font, color);
        let size = (galley.size() + vec2(32.0, 16.0)).max(self.min_size);
        let room = Vec2::splat(4.0);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (space, response) = ui.allocate_exact_size(size + room, sense);
        response.widget_info(|| match self.selected {
            Some(selected) => WidgetInfo::selected(
                WidgetType::SelectableLabel,
                self.enabled,
                selected,
                self.text,
            ),
            None => WidgetInfo::labeled(WidgetType::Button, self.enabled, self.text),
        });
        if !ui.is_rect_visible(space) {
            return response;
        }
        let quiet = self.selected == Some(false);
        let lift = match () {
            () if !self.enabled || quiet && !response.hovered() => 0.0,
            () if response.is_pointer_button_down_on() => 1.0,
            () if response.hovered() => 4.5,
            () => 3.5,
        };
        let sunk = if response.is_pointer_button_down_on() {
            2.0
        } else {
            0.0
        };
        let rect = Rect::from_min_size(space.min + Vec2::splat(sunk), size);
        let sheet = Sheet {
            fill: match self.selected {
                Some(false) => PAPER,
                _ if !self.enabled => CREAM,
                _ => self.fill,
            },
            shadow: INK,
            seed: self.text.bytes().fold(17, |sum, byte| {
                u32::from(byte).wrapping_add(sum.wrapping_mul(31))
            }),
        };
        let painter = ui.painter();
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(4.0),
                CornerRadius::same(CORNER as u8 + 3),
                Stroke::new(2.5, FOCUS),
                egui::StrokeKind::Middle,
            );
        }
        let line = if self.enabled { INK } else { BORDER };
        painter.add(sheet.shapes(rect, lift, line));
        painter.galley(rect.center() - galley.size() / 2.0, galley, color);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// A drawn check box with its label. Reports a change like `egui::Checkbox`.
pub fn check(ui: &mut egui::Ui, value: &mut bool, text: &str) -> Response {
    const BOX: f32 = 26.0;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), hand(18.0), INK);
    let size = vec2(BOX + 12.0 + galley.size().x, BUTTON_HEIGHT);
    let (space, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *value, text));
    let square = Rect::from_min_size(
        pos2(space.left() + 2.0, space.center().y - BOX / 2.0),
        Vec2::splat(BOX),
    );
    let painter = ui.painter();
    if response.has_focus() {
        painter.rect_stroke(
            space.expand(2.0),
            CornerRadius::same(8),
            Stroke::new(2.5, FOCUS),
            egui::StrokeKind::Middle,
        );
    }
    let fill = if *value { GREEN } else { PAPER };
    painter.rect_filled(square, CornerRadius::same(6), fill);
    painter.add(closed(&rounded(square, 6.0), 0.9, INK, 61));
    if *value {
        let at = |x: f32, y: f32| square.min + vec2(x, y) * BOX;
        painter.add(stroke(
            &[at(0.2, 0.5), at(0.42, 0.76), at(0.95, 0.02)],
            3.2,
            INK,
            63,
        ));
    }
    let text_at = pos2(
        square.right() + 12.0,
        space.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_at, galley, INK);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A bar filled with a marker from the left.
pub fn progress(painter: &Painter, rect: Rect, part: f32) {
    let filled = rect.with_max_x(egui::lerp(rect.left()..=rect.right(), part.clamp(0.0, 1.0)));
    painter.rect_filled(filled, CornerRadius::same(6), GREEN);
    painter.add(closed(&rounded(rect, 7.0), 0.9, INK, 71));
}

/// A strip of masking tape on the upper edge of a sheet.
pub fn tape(painter: &Painter, center: Pos2, color: Color32) {
    let along = Vec2::angled(-0.06) * 44.0;
    let across = Vec2::angled(-0.06 + PI / 2.0) * 10.0;
    let corners = [
        center - along - across,
        center + along - across,
        center + along + across,
        center - along + across,
    ];
    painter.add(Shape::convex_polygon(
        corners.to_vec(),
        color.gamma_multiply(0.85),
        Stroke::NONE,
    ));
    for side in [-1.0, 1.0] {
        let edge = center + along * side;
        painter.add(stroke(&[edge - across, edge + across], 1.0, INK, 3));
    }
}

/// What the drawn badge shows about the bot.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Asleep,
    Busy,
    Awake,
    Trouble,
}

impl Mood {
    pub fn color(self) -> Color32 {
        match self {
            Self::Asleep => BORDER,
            Self::Busy => YELLOW,
            Self::Awake => GREEN,
            Self::Trouble => CORAL,
        }
    }
}

/// The badge of the project: a clipboard with a number sign, redrawn in ink.
pub fn badge(painter: &Painter, area: Rect, mood: Mood, frame: u32) {
    let unit = area.width().min(area.height()) / 100.0;
    let center = area.center() + vec2(0.0, 4.0 * unit);
    let at = |x: f32, y: f32| center + vec2(x, y) * unit;
    let board = Rect::from_center_size(center, vec2(66.0, 66.0) * unit);

    painter.add(Shape::convex_polygon(
        blob(at(7.0, 6.0), vec2(43.0, 39.0) * unit),
        mood.color(),
        Stroke::NONE,
    ));
    painter.rect_filled(
        board,
        CornerRadius::same((13.0 * unit).min(255.0) as u8),
        BLUE,
    );
    painter.add(closed(&rounded(board, 13.0 * unit), 1.4, INK, frame));
    let page = board.shrink(8.0 * unit);
    painter.rect_filled(
        page.translate(vec2(1.0, 1.0)),
        CornerRadius::same((8.0 * unit).min(255.0) as u8),
        PAPER,
    );
    painter.add(closed(&rounded(page, 8.0 * unit), 1.2, INK, frame + 1));

    let sign = [
        [at(-5.0, -14.0), at(-10.0, 19.0)],
        [at(9.0, -14.0), at(4.0, 19.0)],
        [at(-16.0, -4.0), at(16.0, -5.0)],
        [at(-18.0, 9.0), at(14.0, 8.0)],
    ];
    for (index, line) in sign.iter().enumerate() {
        painter.add(stroke(line, 5.2 * unit, INK, frame + 2 + index as u32));
    }

    let clip = Rect::from_center_size(at(0.0, -34.0), vec2(30.0, 13.0) * unit);
    painter.rect_filled(clip, CornerRadius::same(5), YELLOW);
    painter.add(closed(&rounded(clip, 5.0 * unit), 1.0, INK, frame + 7));
    let lamp = at(0.0, -41.0);
    painter.circle_filled(lamp, 6.0 * unit, mood.color());
    painter.add(closed(
        &blob(lamp, Vec2::splat(6.0 * unit)),
        0.7,
        INK,
        frame + 8,
    ));

    match mood {
        Mood::Awake => {
            for (index, angle) in [-2.45_f32, -2.0, -1.14, -0.69].into_iter().enumerate() {
                let ray = Vec2::angled(angle) * unit;
                painter.add(stroke(
                    &[lamp + ray * 10.0, lamp + ray * 16.0],
                    PEN + 0.4,
                    INK,
                    frame + 20 + index as u32,
                ));
            }
        }
        Mood::Asleep => {
            for (size, x, y) in [(4.0, 25.0, -40.0), (6.0, 33.0, -48.0)] {
                painter.add(Shape::line(
                    vec![
                        at(x, y),
                        at(x + size, y),
                        at(x, y + size),
                        at(x + size, y + size),
                    ],
                    Stroke::new(PEN, INK),
                ));
            }
        }
        Mood::Busy | Mood::Trouble => {}
    }
}

/// Dashed rings around the badge, wider and paler with the distance.
pub fn rings(painter: &Painter, center: Pos2, radius: f32, count: u32) {
    for index in 0..count {
        let distance = radius + index as f32 * 15.0;
        let mut path = by_hand(
            &blob(center, vec2(distance * 1.12, distance)),
            true,
            4.0,
            400 + index,
        );
        if let Some(first) = path.first().copied() {
            path.push(first);
        }
        let color = BORDER.gamma_multiply(1.0 - index as f32 / count as f32 * 0.75);
        painter.extend(Shape::dashed_line(&path, Stroke::new(1.3, color), 5.0, 5.0));
    }
}

#[derive(Clone, Copy)]
pub enum Doodle {
    Card,
    Talk,
    Die,
}

pub fn doodle(painter: &Painter, rect: Rect, kind: Doodle) {
    let unit = rect.width() / 48.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let line = |points: &[Pos2], seed| painter.add(stroke(points, PEN, INK, seed));
    match kind {
        Doodle::Card => {
            let card = Rect::from_min_max(at(2.0, 9.0), at(46.0, 40.0));
            painter.rect_filled(card, CornerRadius::same(5), PAPER);
            painter.add(closed(&rounded(card, 5.0), 0.9, INK, 31));
            painter.add(closed(
                &blob(at(14.0, 20.0), Vec2::splat(4.5 * unit)),
                0.5,
                INK,
                32,
            ));
            line(
                &[at(7.0, 34.0), at(9.0, 28.0), at(19.0, 28.0), at(21.0, 34.0)],
                33,
            );
            line(&[at(27.0, 18.0), at(41.0, 18.0)], 34);
            line(&[at(27.0, 25.0), at(41.0, 25.0)], 35);
            line(&[at(27.0, 32.0), at(35.0, 32.0)], 36);
        }
        Doodle::Talk => {
            for (corner, size, tail, seed) in [
                (
                    at(2.0, 5.0),
                    vec2(29.0, 21.0),
                    [at(9.0, 26.0), at(7.0, 33.0), at(16.0, 26.0)],
                    41,
                ),
                (
                    at(18.0, 19.0),
                    vec2(28.0, 19.0),
                    [at(33.0, 38.0), at(40.0, 45.0), at(40.0, 38.0)],
                    43,
                ),
            ] {
                let bubble = Rect::from_min_size(corner, size * unit);
                painter.rect_filled(bubble, CornerRadius::same(7), PAPER);
                painter.add(closed(&rounded(bubble, 7.0), 0.9, INK, seed));
                painter.add(Shape::convex_polygon(tail.to_vec(), PAPER, Stroke::NONE));
                line(&tail, seed + 1);
            }
            line(&[at(25.0, 26.0), at(39.0, 26.0)], 46);
            line(&[at(25.0, 32.0), at(34.0, 32.0)], 47);
        }
        Doodle::Die => {
            let turned = |x: f32, y: f32| {
                at(24.0, 24.0) + egui::emath::Rot2::from_angle(-0.2) * (vec2(x, y) * unit)
            };
            let corners = [
                turned(-17.0, -17.0),
                turned(17.0, -17.0),
                turned(17.0, 17.0),
                turned(-17.0, 17.0),
            ];
            painter.add(Shape::convex_polygon(corners.to_vec(), PAPER, Stroke::NONE));
            painter.add(closed(&corners, 1.2, INK, 51));
            for (x, y) in [
                (-8.5, -8.5),
                (8.5, 8.5),
                (0.0, 0.0),
                (8.5, -8.5),
                (-8.5, 8.5),
            ] {
                painter.circle_filled(turned(x, y), 2.8 * unit, INK);
            }
        }
    }
}
