//! Drawing of the window. State and actions of the application live in the parent module.
use super::{
    App, Tab, TokenSource,
    appearance::*,
    controller::Phase,
    preview,
    sketch::{self, Button, Doodle, Mood, Sheet},
};
use crate::{infrastructure::update::State, locales::LANGUAGES};
use eframe::egui::{self, Align, Color32, Layout, Rect, RichText, Sense, Vec2, pos2, vec2};

const WIDE: f32 = 880.0;
const GAP: f32 = 18.0;

/// Colour of the page for every command of the preview.
const COMMAND_COLORS: [Color32; 7] = [YELLOW, BLUE, GREEN, CORAL, YELLOW, GREEN, BLUE];

fn title(text: &str, size: f32) -> RichText {
    RichText::new(text).font(hand(size)).color(INK)
}

fn note(text: impl Into<String>) -> RichText {
    RichText::new(text).size(13.0).color(MUTED)
}

/// A title with a marker stroke under it.
fn marked_title(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    let place = ui.painter().add(egui::Shape::Noop);
    let response = ui.label(title(text, size));
    let painter = ui.painter();
    let line = response.rect;
    let y = line.bottom() - line.height() * 0.2;
    painter.set(
        place,
        sketch::stroke(
            &[
                pos2(line.left() - 4.0, y + 2.0),
                pos2(line.right() + 8.0, y - 2.0),
            ],
            size * 0.36,
            color,
            size as u32,
        ),
    );
}

/// Two parts side by side in a wide window, one under the other in a narrow one.
fn pair(
    ui: &mut egui::Ui,
    share: f32,
    app: &mut App,
    left: impl FnOnce(&mut App, &mut egui::Ui),
    right: impl FnOnce(&mut App, &mut egui::Ui),
) {
    if ui.available_width() < WIDE {
        left(app, ui);
        ui.add_space(GAP);
        right(app, ui);
        return;
    }
    let width = ui.available_width() - GAP;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let column = |ui: &mut egui::Ui, width: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.x = 12.0;
                add(ui);
            });
        };
        let (mut left, mut right) = (Some(left), Some(right));
        column(ui, width * share, &mut |ui| {
            if let Some(add) = left.take() {
                add(app, ui);
            }
        });
        column(ui, width * (1.0 - share), &mut |ui| {
            if let Some(add) = right.take() {
                add(app, ui);
            }
        });
    });
}

impl App {
    fn mood(&self) -> Mood {
        match self.controller.phase {
            Phase::Idle => Mood::Asleep,
            Phase::Connecting | Phase::Stopping => Mood::Busy,
            Phase::Running if self.controller.had_errors => Mood::Trouble,
            Phase::Running => Mood::Awake,
        }
    }

    fn status(&self) -> &'static str {
        match self.controller.phase {
            Phase::Idle => "Бот спит",
            Phase::Connecting => "Подключается…",
            Phase::Running if self.controller.had_errors => "Работает, но были ошибки",
            Phase::Running => "Бот на связи",
            Phase::Stopping => "Останавливается…",
        }
    }

    fn run_button(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let active = self.controller.active();
        let (text, color) = if active {
            ("Остановить бота", CORAL)
        } else {
            ("Запустить бота", GREEN)
        };
        let clicked = Button::new(text)
            .fill(color)
            .font(hand(19.0))
            .min_size(vec2(190.0, 50.0))
            .enabled(self.controller.phase != Phase::Stopping)
            .show(ui)
            .clicked();
        if clicked {
            if active {
                self.stop();
            } else {
                self.start(ctx);
            }
        }
    }

    pub(super) fn header(&mut self, root: &mut egui::Ui, ctx: &egui::Context) {
        egui::Panel::top("header")
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(CANVAS).inner_margin(egui::Margin {
                left: 28,
                right: 22,
                top: 14,
                bottom: 2,
            }))
            .show(root, |ui| {
                Sheet::new(PAPER, INK, 2).show(ui, 10, |ui| {
                    ui.horizontal(|ui| {
                        let (space, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                        sketch::badge(ui.painter(), space, self.mood(), 90);
                        if ui.available_width() > 720.0 {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(title("Telegram My ID", 21.0));
                                ui.label(note("Ваш бот в одном окне"));
                            });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if Button::new("Справка").fill(YELLOW).show(ui).clicked() {
                                self.help = !self.help;
                            }
                            for (tab, label) in [
                                (Tab::Settings, "Настройки"),
                                (Tab::Commands, "Команды"),
                                (Tab::Overview, "Обзор"),
                            ] {
                                if Button::new(label)
                                    .fill(GREEN)
                                    .selected(self.tab == tab)
                                    .show(ui)
                                    .clicked()
                                {
                                    self.tab = tab;
                                }
                            }
                        });
                    });
                });
            });
        egui::Panel::bottom("status")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(CANVAS)
                    .inner_margin(egui::Margin::symmetric(30, 9)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    let (space, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    ui.painter()
                        .circle(space.center(), 5.0, self.mood().color(), (1.5, INK));
                    ui.label(note(self.status()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if Button::new(concat!("Версия ", env!("CARGO_PKG_VERSION")))
                            .font(hand(13.0))
                            .fill(YELLOW)
                            .min_size(vec2(0.0, 28.0))
                            .show(ui)
                            .on_hover_text("Открыть обновления")
                            .clicked()
                        {
                            self.tab = Tab::Settings;
                        }
                        ui.add_space(10.0);
                        ui.label(note("Esc: остановить"));
                        ui.add_space(10.0);
                        ui.label(note(if cfg!(target_os = "macos") {
                            "⌘ Enter: запустить"
                        } else {
                            "Ctrl Enter: запустить"
                        }));
                    });
                });
            });
        self.help_window(ctx);
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        egui::Window::new(title("Как пользоваться", 20.0))
            .id(egui::Id::new("help"))
            .open(&mut self.help)
            .collapsible(false)
            .resizable(false)
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(20))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(480.0);
                for (heading, text) in [
                    (
                        "Запуск",
                        "1. В настройках выберите свой .env с TELOXIDE_TOKEN или введите токен на время сессии.\n2. Выберите папку данных и при желании сохраните пути.\n3. Нажмите «Запустить бота», найдите его в Telegram и отправьте /start.",
                    ),
                    (
                        "Один токен, одна копия",
                        "Не запускайте этот же токен одновременно в другом приложении или в терминале.",
                    ),
                    (
                        "Закрытие окна",
                        "По умолчанию бот останавливается вместе с окном. В настройках можно разрешить ему работать дальше.",
                    ),
                    (
                        "Приватность",
                        "Токен не записывается в настройки. Журнал хранит последние 150 событий только в памяти. Вкладка «Команды» ничего не отправляет.",
                    ),
                ] {
                    ui.label(title(heading, 16.0));
                    ui.label(text);
                    ui.add_space(8.0);
                }
            });
    }

    pub(super) fn overview(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let wide = ui.available_width() >= WIDE;
        ui.horizontal_top(|ui| {
            let width = ui.available_width() - if wide { 330.0 } else { 0.0 };
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.add_space(26.0);
                marked_title(ui, "Бот под рукой", 50.0, YELLOW);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Он подскажет людям их Telegram ID, бросит кубик\nи выберет за них, если они не могут решить.",
                    )
                    .size(18.0)
                    .color(BODY),
                );
                ui.add_space(16.0);
                ui.horizontal_wrapped(|ui| {
                    self.run_button(ui, ctx);
                    if Button::new("Настроить подключение")
                        .min_size(vec2(0.0, 50.0))
                        .show(ui)
                        .clicked()
                    {
                        self.tab = Tab::Settings;
                    }
                });
                if let Some(error) = &self.error {
                    ui.add_space(6.0);
                    ui.colored_label(ERROR, error);
                }
            });
            if wide {
                let (space, _) = ui.allocate_exact_size(vec2(310.0, 236.0), Sense::hover());
                sketch::rings(ui.painter(), space.center(), 78.0, 4);
                // A working bot is redrawn twice a second, a sleeping one keeps still.
                let frame = match self.mood() {
                    Mood::Awake | Mood::Busy => (ctx.input(|input| input.time) * 2.0) as u32 % 3,
                    _ => 0,
                };
                let area = Rect::from_center_size(space.center(), Vec2::splat(196.0));
                sketch::badge(ui.painter(), area, self.mood(), 60 + frame * 40);
            }
        });
        ui.add_space(14.0);
        pair(
            ui,
            0.38,
            self,
            |app, ui| app.connection_card(ui),
            |app, ui| app.journal(ui),
        );
        ui.add_space(12.0);
        let cards = [
            (
                YELLOW,
                Doodle::Card,
                "Ваш ID",
                "Номер, профиль и факты\nо самом номере",
            ),
            (
                BLUE,
                Doodle::Talk,
                "Шесть языков",
                "Русский, English, Español,\n한국어, 日本語, 简体中文",
            ),
            (
                GREEN,
                Doodle::Die,
                "Случай решит",
                "Число из диапазона\nили вариант из списка",
            ),
        ];
        if wide {
            ui.columns(3, |columns| {
                for (column, card) in columns.iter_mut().zip(cards) {
                    Self::feature(column, card);
                }
            });
        } else {
            for card in cards {
                Self::feature(ui, card);
                ui.add_space(6.0);
            }
        }
    }

    fn feature(ui: &mut egui::Ui, (color, doodle, heading, text): (Color32, Doodle, &str, &str)) {
        Sheet::new(color, INK, doodle as u32 + 70).show(ui, 14, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(66.0);
                let (space, _) = ui.allocate_exact_size(Vec2::splat(54.0), Sense::hover());
                sketch::doodle(ui.painter(), space, doodle);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(title(heading, 19.0));
                    ui.label(RichText::new(text).size(13.0).color(INK));
                });
            });
        });
    }

    fn connection_card(&mut self, ui: &mut egui::Ui) {
        Sheet::new(INK, BLUE, 6).show(ui, 20, |ui| {
            ui.set_min_height(158.0);
            let light = |text: String| RichText::new(text).color(CREAM);
            ui.label(
                RichText::new(self.status())
                    .font(hand(27.0))
                    .color(match self.mood() {
                        Mood::Asleep => CREAM,
                        mood => mood.color(),
                    }),
            );
            ui.add_space(6.0);
            if let Some((username, id)) = &self.controller.identity {
                ui.label(light(format!("@{username}")).font(hand(19.0)));
                ui.label(light(format!("ID {id}")).monospace());
            } else {
                ui.label(light(
                    "Имя и ID бота появятся здесь после подключения к Telegram.".into(),
                ));
            }
            ui.add_space(8.0);
            let source = if self.controller.active() {
                "Токен в памяти рабочего процесса".into()
            } else {
                match self.token_source {
                    TokenSource::File => self
                        .settings
                        .env_file
                        .as_ref()
                        .and_then(|path| path.file_name())
                        .map(|name| format!("Источник токена: {}", name.to_string_lossy()))
                        .unwrap_or_else(|| "Токен ещё не выбран".into()),
                    TokenSource::Temporary => "Токен на время сессии".into(),
                }
            };
            ui.label(light(source).size(13.0));
            if let Some(started) = self.started {
                let seconds = started.elapsed().as_secs();
                ui.label(
                    light(format!(
                        "Время с запуска: {}:{:02}:{:02}",
                        seconds / 3600,
                        seconds / 60 % 60,
                        seconds % 60
                    ))
                    .size(13.0),
                );
            }
        });
    }

    fn journal(&mut self, ui: &mut egui::Ui) {
        let sheet =
            Sheet::new(PAPER, BLUE, 8).show(ui, 20, |ui| {
                ui.set_min_height(158.0);
                ui.horizontal(|ui| {
                    ui.label(title("Журнал", 22.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if Button::new("Очистить")
                            .font(hand(14.0))
                            .min_size(vec2(0.0, 32.0))
                            .enabled(!self.logs.is_empty())
                            .show(ui)
                            .clicked()
                        {
                            self.logs.clear();
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .id_salt("event-log")
                    .auto_shrink([false, false])
                    .max_height(112.0)
                    .min_scrolled_height(112.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.logs.is_empty() {
                            ui.label(note("Пока пусто. События появятся после запуска бота."));
                        }
                        for entry in &self.logs {
                            ui.horizontal_top(|ui| {
                                ui.label(
                                    RichText::new(&entry.time)
                                        .monospace()
                                        .size(13.0)
                                        .color(MUTED),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&entry.text)
                                            .size(14.0)
                                            .color(if entry.error { ERROR } else { BODY }),
                                    )
                                    .wrap(),
                                );
                            });
                        }
                    });
            });
        sketch::tape(ui.painter(), sheet.rect.center_top(), YELLOW);
    }

    pub(super) fn commands(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        marked_title(ui, "Что умеет бот", 34.0, GREEN);
        ui.label(
            RichText::new("Так бот ответит в Telegram. Здесь ничего не отправляется, а пользователь Alex вымышлен.")
                .color(BODY),
        );
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            for (index, (_, name, _)) in LANGUAGES.iter().enumerate() {
                if Button::new(name)
                    .font(hand(15.0))
                    .fill(YELLOW)
                    .selected(self.language == index)
                    .show(ui)
                    .clicked()
                {
                    self.language = index;
                }
            }
        });
        ui.add_space(12.0);
        pair(
            ui,
            0.3,
            self,
            |app, ui| app.command_list(ui),
            |app, ui| app.command_preview(ui),
        );
    }

    fn command_list(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 6.0;
        // A column beside the answer, or short buttons in rows above it.
        let column = ui.available_width() < WIDE / 2.0;
        let buttons = |ui: &mut egui::Ui| {
            let width = if column {
                ui.available_width() - 8.0
            } else {
                0.0
            };
            for (index, (command, description)) in preview::COMMANDS.iter().enumerate() {
                let clicked = Button::new(command)
                    .font(egui::FontId::monospace(15.0))
                    .fill(COMMAND_COLORS[index])
                    .min_size(vec2(width, BUTTON_HEIGHT))
                    .selected(self.command == index)
                    .show(ui)
                    .on_hover_text(*description)
                    .clicked();
                if clicked {
                    self.command = index;
                }
            }
        };
        if column {
            ui.vertical(buttons);
        } else {
            ui.horizontal_wrapped(buttons);
        }
    }

    fn command_preview(&mut self, ui: &mut egui::Ui) {
        let (command, description) = preview::COMMANDS[self.command];
        let color = COMMAND_COLORS[self.command];
        Sheet::new(color, INK, 20 + self.command as u32).show(ui, 22, |ui| {
            ui.label(title(description, 20.0));
            ui.add_space(6.0);
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                egui::Frame::new()
                    .fill(INK)
                    .corner_radius(egui::CornerRadius {
                        nw: 14,
                        ne: 14,
                        sw: 14,
                        se: 3,
                    })
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.label(RichText::new(command).monospace().color(CREAM));
                    });
            });
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(PAPER)
                .stroke((1.5, INK))
                .corner_radius(egui::CornerRadius {
                    nw: 14,
                    ne: 14,
                    sw: 3,
                    se: 14,
                })
                .inner_margin(18)
                .show(ui, |ui| {
                    ui.set_max_width((ui.available_width() - 40.0).max(200.0));
                    ui.label(
                        RichText::new(preview::text(self.command, LANGUAGES[self.language].0))
                            .color(INK),
                    );
                });
        });
    }

    pub(super) fn configuration(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.add_space(4.0);
        marked_title(ui, "Подключение", 34.0, BLUE);
        ui.label(
            RichText::new(
                "Нужен свой бот от @BotFather. Токен не сохраняется в настройках приложения.",
            )
            .color(BODY),
        );
        if self.controller.active() {
            ui.label(RichText::new("Остановите бота, чтобы изменить подключение.").color(ERROR));
        }
        ui.add_space(12.0);
        pair(
            ui,
            0.5,
            self,
            |app, ui| app.token_card(ui),
            |app, ui| app.data_card(ui),
        );
        ui.add_space(12.0);
        pair(
            ui,
            0.5,
            self,
            |app, ui| app.closing_card(ui),
            |app, ui| app.update_card(ui),
        );
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            self.run_button(ui, ctx);
            if Button::new("Сохранить пути")
                .min_size(vec2(0.0, 50.0))
                .enabled(!self.controller.active())
                .show(ui)
                .clicked()
            {
                match self.settings.save() {
                    Ok(()) => {
                        self.error = None;
                        self.log(
                            "Пути настроек сохранены. Токен в настройки не записывался.",
                            false,
                        );
                    }
                    Err(error) => self.error = Some(error),
                }
            }
        });
        if let Some(error) = &self.error {
            ui.add_space(6.0);
            ui.colored_label(ERROR, error);
        }
    }

    fn token_card(&mut self, ui: &mut egui::Ui) {
        let sheet = Sheet::new(PAPER, YELLOW, 12).show(ui, 22, |ui| {
            ui.set_min_height(212.0);
            ui.add_enabled_ui(!self.controller.active(), |ui| {
                ui.label(title("Токен бота", 21.0));
                ui.horizontal_wrapped(|ui| {
                    for (source, label) in [
                        (TokenSource::File, "Из файла .env"),
                        (TokenSource::Temporary, "Ввести на сессию"),
                    ] {
                        if Button::new(label)
                            .font(hand(15.0))
                            .fill(YELLOW)
                            .enabled(ui.is_enabled())
                            .selected(self.token_source == source)
                            .show(ui)
                            .clicked()
                            && self.token_source != source
                        {
                            self.token_source = source;
                            self.error = None;
                        }
                    }
                });
                ui.add_space(4.0);
                match self.token_source {
                    TokenSource::File => {
                        let path = self.settings.env_file.as_ref();
                        ui.label(
                            path.map(|path| path.display().to_string())
                                .unwrap_or_else(|| "Файл не выбран".into()),
                        );
                        if Button::new("Выбрать .env…")
                            .font(hand(15.0))
                            .enabled(ui.is_enabled())
                            .show(ui)
                            .clicked()
                            && let Some(path) = rfd::FileDialog::new()
                                .set_title("Выберите .env с TELOXIDE_TOKEN")
                                .pick_file()
                        {
                            self.settings.env_file = Some(path);
                            self.error = None;
                        }
                        ui.label(note(
                            "Содержимое файла не показывается. В диалоге macOS ⌘⇧. открывает скрытые файлы.",
                        ));
                    }
                    TokenSource::Temporary => {
                        ui.add_sized(
                            [ui.available_width(), 44.0],
                            egui::TextEdit::singleline(&mut self.temporary_token)
                                .password(true)
                                .hint_text("123456789:токен от @BotFather")
                                .margin(vec2(12.0, 10.0)),
                        );
                        ui.label(note(
                            "Токен останется только в памяти, пока бот не остановлен. Вставьте его целиком, без пробелов.",
                        ));
                    }
                }
            });
        });
        sketch::tape(ui.painter(), sheet.rect.center_top(), BLUE);
    }

    fn data_card(&mut self, ui: &mut egui::Ui) {
        let sheet = Sheet::new(PAPER, GREEN, 14).show(ui, 22, |ui| {
            ui.set_min_height(212.0);
            ui.add_enabled_ui(!self.controller.active(), |ui| {
                ui.label(title("Папка данных", 21.0));
                ui.label(self.settings.data_dir.display().to_string());
                if Button::new("Выбрать папку…")
                    .font(hand(15.0))
                    .enabled(ui.is_enabled())
                    .show(ui)
                    .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("Папка с languages.json")
                        .pick_folder()
                {
                    self.settings.data_dir = path;
                }
                ui.label(note(
                    "Здесь лежит languages.json с языками, которые выбрали пользователи. Прежняя база бота находится в rust/src/db/data; сама она не переносится.",
                ));
            });
        });
        sketch::tape(ui.painter(), sheet.rect.center_top(), YELLOW);
    }

    fn update_card(&mut self, ui: &mut egui::Ui) {
        Sheet::new(PAPER, YELLOW, 18).show(ui, 18, |ui| {
            ui.set_min_height(118.0);
            let state = self.updater.state.clone();
            let (heading, text) = match &state {
                State::Idle => (
                    concat!("Версия ", env!("CARGO_PKG_VERSION")).to_owned(),
                    "Приложение обращается к GitHub, только когда вы нажмёте кнопку.".to_owned(),
                ),
                State::Checking => ("Проверяю…".into(), "Спрашиваю GitHub о последнем выпуске.".into()),
                State::Current => (
                    "У вас последняя версия".into(),
                    concat!("Установлена ", env!("CARGO_PKG_VERSION"), ".").into(),
                ),
                State::Available(release) => (
                    format!("Есть версия {}", release.version),
                    "Установщик загрузится в папку «Загрузки», его контрольная сумма проверится.".into(),
                ),
                State::Downloading(percent) => (format!("Загружаю: {percent}%"), "Бот продолжает работать.".into()),
                State::Ready(_) => (
                    "Обновление загружено".into(),
                    "Контрольная сумма совпала. Бот остановится, окно закроется и откроется установщик.".into(),
                ),
                State::Failed(error) => ("Не получилось обновить".into(), error.clone()),
            };
            ui.label(title(&heading, 18.0));
            ui.label(note(text));
            ui.add_space(4.0);
            let button = |text| Button::new(text).font(hand(15.0)).fill(YELLOW);
            match state {
                State::Checking => {}
                State::Downloading(percent) => {
                    let width = ui.available_width() - 8.0;
                    let (space, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
                    sketch::progress(ui.painter(), space, f32::from(percent) / 100.0);
                }
                State::Available(release) => {
                    if button("Загрузить").show(ui).clicked() {
                        self.updater.download(release);
                    }
                }
                State::Ready(path) => {
                    let waiting = self.installer.is_some();
                    if button("Закрыть и установить").enabled(!waiting).show(ui).clicked() {
                        if self.controller.active() {
                            self.stop();
                        }
                        if !self.controller.active() || self.controller.phase == Phase::Stopping {
                            self.installer = Some(path);
                        }
                    }
                }
                State::Idle | State::Current | State::Failed(_) => {
                    if button("Проверить обновления").show(ui).clicked() {
                        self.updater.check();
                    }
                }
            }
        });
    }

    fn closing_card(&mut self, ui: &mut egui::Ui) {
        Sheet::new(PAPER, BLUE, 16).show(ui, 18, |ui| {
            ui.set_min_height(118.0);
            let previous = self.behavior;
            let changed = sketch::check(ui, &mut self.behavior.keep_running_on_close, "Бот работает и после закрытия окна")
                .changed();
            if changed {
                match self.behavior.save() {
                    Ok(()) => {
                        self.controller.keep_running_on_close =
                            self.behavior.keep_running_on_close;
                        self.error = None;
                    }
                    Err(error) => {
                        self.behavior = previous;
                        self.error = Some(error);
                    }
                }
            }
            ui.label(note(
                "Сохраняется сразу. Остановить бота можно, снова открыв окно. Он работает, пока компьютер включён и не спит; после перезагрузки сам не запускается.",
            ));
        });
    }
}
