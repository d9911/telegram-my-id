pub mod appearance;
pub(crate) mod controller;
mod preview;
mod sketch;
mod views;
use crate::{
    bootstrap::runtime::{BotEvent, RunConfig},
    infrastructure::{
        settings::{self, Settings},
        update::{self, Updater},
    },
};
use appearance::*;
use controller::{Controller, Phase};
use eframe::egui;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Overview,
    Commands,
    Settings,
}
#[derive(Clone, Copy, PartialEq)]
enum TokenSource {
    File,
    Temporary,
}
struct LogEntry {
    time: String,
    text: String,
    error: bool,
}
pub struct App {
    controller: Controller,
    settings: Settings,
    token_source: TokenSource,
    temporary_token: String,
    tab: Tab,
    logs: VecDeque<LogEntry>,
    error: Option<String>,
    command: usize,
    language: usize,
    started: Option<Instant>,
    closing: bool,
    help: bool,
    updater: Updater,
    /// A downloaded installer that waits until the bot has stopped.
    installer: Option<std::path::PathBuf>,
    behavior: crate::bootstrap::background::Behavior,
}
impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply(&cc.egui_ctx);
        let (settings, error) = match Settings::load() {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(e)),
        };
        let (behavior, behavior_error) = match crate::bootstrap::background::Behavior::load() {
            Ok(value) => (value, None),
            Err(error) => (
                crate::bootstrap::background::Behavior::default(),
                Some(error),
            ),
        };
        let mut controller = Controller::default();
        controller.keep_running_on_close = behavior.keep_running_on_close;
        let mut app = Self {
            controller,
            settings,
            token_source: TokenSource::File,
            temporary_token: String::new(),
            tab: Tab::Overview,
            logs: VecDeque::new(),
            error: error.or(behavior_error),
            command: 1,
            language: 0,
            started: None,
            closing: false,
            help: false,
            updater: Updater::default(),
            installer: None,
            behavior,
        };
        app.poll();
        app.log(
            if app.controller.active() {
                "Управление подключено к фоновому боту."
            } else {
                "Приложение открыто. Бот остановлен; подключение начнётся по кнопке."
            },
            false,
        );
        app
    }
    fn log(&mut self, text: impl Into<String>, error: bool) {
        self.logs.push_back(LogEntry {
            time: chrono::Local::now().format("%H:%M:%S").to_string(),
            text: text.into(),
            error,
        });
        while self.logs.len() > 150 {
            self.logs.pop_front();
        }
    }
    fn start(&mut self, ctx: &egui::Context) {
        let token = match self.token_source {
            TokenSource::File => self
                .settings
                .env_file
                .as_ref()
                .ok_or_else(|| "Выберите файл .env во вкладке «Настройки».".to_owned())
                .and_then(|p| settings::read_credentials(p)),
            TokenSource::Temporary => {
                settings::validate_token(&self.temporary_token).map(|()| settings::Credentials {
                    token: self.temporary_token.clone(),
                    proxy: None,
                })
            }
        };
        let result = token.and_then(|credentials| {
            self.controller.start(
                RunConfig {
                    token: credentials.token,
                    proxy: credentials.proxy,
                    data_dir: self.settings.data_dir.clone(),
                },
                ctx.clone(),
            )
        });
        match result {
            Ok(()) => {
                self.error = None;
                self.started = Some(Instant::now());
                self.log("Запуск. Проверяю токен и подключение к Telegram…", false);
            }
            Err(error) => {
                self.log(error.clone(), true);
                self.error = Some(error);
                self.tab = Tab::Settings;
            }
        }
    }
    fn stop(&mut self) {
        match self.controller.stop() {
            Ok(()) => self.log("Запрошена остановка. Завершаю текущие обработчики…", false),
            Err(error) => {
                self.error = Some(error.clone());
                self.log(error, true);
            }
        }
    }
    /// The installer replaces the running files, so the bot and the window close first.
    fn install_update(&mut self, ctx: &egui::Context) {
        let Some(path) = &self.installer else {
            return;
        };
        if self.controller.active() {
            return;
        }
        match update::open_installer(path) {
            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(error) => self.updater.state = update::State::Failed(error),
        }
        self.installer = None;
    }
    fn poll(&mut self) {
        self.updater.poll();
        for event in self.controller.poll() {
            match event {
                BotEvent::Connecting => {}
                BotEvent::Connected { username, id } => self.log(
                    format!("Telegram подтвердил @{username} · ID {id}. Запущен long polling."),
                    false,
                ),
                BotEvent::Stopping => {}
                BotEvent::Stopped => {
                    self.log("Бот остановлен.", false);
                    self.started = None;
                }
                BotEvent::Error(error) => {
                    self.error = Some(error.clone());
                    self.log(error, true);
                }
            }
        }
    }
}
impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.poll();
        if ctx.input(|i| i.viewport().close_requested())
            && self.controller.active()
            && !self.behavior.keep_running_on_close
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing = true;
            if self.controller.phase != Phase::Stopping {
                self.stop();
            }
        }
        if self.closing && !self.controller.active() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if !self.controller.active()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter))
        {
            self.start(&ctx);
        }
        if self.controller.active()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.stop();
        }
        self.install_update(&ctx);
        self.header(root, &ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(CANVAS)
                    .inner_margin(egui::Margin::symmetric(28, 20)),
            )
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("workspace")
                    .show(ui, |ui| match self.tab {
                        Tab::Overview => self.overview(ui, &ctx),
                        Tab::Commands => self.commands(ui),
                        Tab::Settings => self.configuration(ui, &ctx),
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}
