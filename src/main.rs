#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke};

const BG: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
const SURFACE: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const RAISED: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);
const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
const BORDER_STRONG: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
const MUTED: Color32 = Color32::from_rgb(0xBD, 0xBD, 0xBD);
const LABEL: Color32 = Color32::from_rgb(0x8A, 0x8A, 0x8A);
const CRIMSON: Color32 = Color32::from_rgb(0x98, 0x1B, 0x1E);
const POSITIVE: Color32 = Color32::from_rgb(0x4C, 0xC3, 0x8A);
const WARNING: Color32 = Color32::from_rgb(0xE8, 0xB0, 0x4B);
const NEGATIVE: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);

#[cfg(windows)]
static STOP: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static BLOCK_KEYS: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static BLOCK_MOUSE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static EMERGENCY_USED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static ESC_HELD: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static ESC_LAST_DOWN: AtomicU32 = AtomicU32::new(0);
#[cfg(windows)]
static CTRL_LEFT_HELD: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static CTRL_RIGHT_HELD: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static ALT_LEFT_HELD: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static ALT_RIGHT_HELD: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
struct SessionOptions {
    seconds: u64,
    keyboard: bool,
    mouse: bool,
    sound: bool,
}

enum SessionMessage {
    Started(Instant, u64),
    Finished,
    Interrupted,
    Failed(String),
}

#[derive(PartialEq)]
enum ScreenState {
    Ready,
    Running,
    Finished,
    Interrupted,
    Error(String),
}

struct CleanApp {
    minutes: u64,
    keyboard: bool,
    mouse: bool,
    sound: bool,
    state: ScreenState,
    began: Option<Instant>,
    total_seconds: u64,
    receiver: Receiver<SessionMessage>,
    sender: Sender<SessionMessage>,
    topmost: bool,
}

impl CleanApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let (sender, receiver) = mpsc::channel();
        Self {
            minutes: 5,
            keyboard: true,
            mouse: true,
            sound: true,
            state: ScreenState::Ready,
            began: None,
            total_seconds: 0,
            receiver,
            sender,
            topmost: false,
        }
    }

    fn start(&mut self) {
        let opts = SessionOptions {
            seconds: self.minutes * 60,
            keyboard: self.keyboard,
            mouse: self.mouse,
            sound: self.sound,
        };
        let tx = self.sender.clone();
        self.state = ScreenState::Running;
        self.began = Some(Instant::now());
        self.total_seconds = opts.seconds;
        thread::spawn(move || run_session(opts, tx));
    }

    fn receive_messages(&mut self) {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                SessionMessage::Started(started, seconds) => {
                    self.began = Some(started);
                    self.total_seconds = seconds;
                    self.state = ScreenState::Running;
                }
                SessionMessage::Finished => {
                    self.state = ScreenState::Finished;
                    self.began = None;
                }
                SessionMessage::Interrupted => {
                    self.state = ScreenState::Interrupted;
                    self.began = None;
                }
                SessionMessage::Failed(reason) => {
                    self.state = ScreenState::Error(reason);
                    self.began = None;
                }
            }
        }
    }

    fn remaining(&self) -> u64 {
        self.began
            .map(|start| self.total_seconds.saturating_sub(start.elapsed().as_secs()))
            .unwrap_or(0)
    }

    fn draw_brand_header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            self.draw_brand_mark(ui);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Paleksi\u{0107} Clean")
                        .font(egui::FontId::new(17.0, FontFamily::Name("Manrope".into())))
                        .color(TEXT)
                        .strong(),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(if self.state == ScreenState::Running {
                        "Čišćenje u toku"
                    } else {
                        "Spremno"
                    })
                    .font(egui::FontId::new(12.0, FontFamily::Name("Inter".into())))
                    .color(POSITIVE)
                    .color(if self.state == ScreenState::Running {
                        CRIMSON
                    } else {
                        MUTED
                    }),
                );
            });
        });
    }

    fn draw_brand_mark(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(11), SURFACE);
        painter.rect_stroke(
            rect,
            egui::CornerRadius::same(11),
            Stroke::new(1.0_f32, BORDER),
            egui::StrokeKind::Inside,
        );
        let key_w = 4.3;
        let key_h = 3.4;
        let gap = 2.0;
        for row in 0..3 {
            let y = rect.top() + 12.0 + row as f32 * 6.2;
            for col in 0..5 {
                let key = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 8.0 + col as f32 * (key_w + gap), y),
                    egui::vec2(key_w, key_h),
                );
                painter.rect_filled(key, egui::CornerRadius::same(1), TEXT);
            }
        }
        painter.circle_filled(
            egui::pos2(rect.right() - 5.5, rect.bottom() - 5.5),
            3.0,
            CRIMSON,
        );
    }
}

impl eframe::App for CleanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_messages();
        let running = self.state == ScreenState::Running;
        if running != self.topmost {
            let level = if running {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            if running {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            self.topmost = running;
        }
        if running {
            ctx.request_repaint_after(Duration::from_millis(200));
        }

        let frame = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin::same(24));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            self.draw_brand_header(ui);
            ui.add_space(26.0);
            if running {
                self.running_panel(ui);
            } else {
                self.setup_panel(ui);
            }
        });
        if self.state == ScreenState::Running && !self.topmost {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.topmost = true;
        }
    }
}

impl CleanApp {
    fn setup_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("O\u{010D}isti tastaturu i mi\u{0161}.")
                        .font(egui::FontId::new(31.0, FontFamily::Name("Manrope".into())))
                        .color(TEXT)
                        .strong(),
                );
                ui.add_space(7.0);
                ui.label(
                    RichText::new("Izaberi ure\u{0111}aje. Mi \u{0107}emo ih privremeno zaklju\u{010D}ati dok bri\u{0161}e\u{0161}.")
                        .font(egui::FontId::new(14.0, FontFamily::Name("Inter".into())))
                        .color(MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), draw_hero_art);
        });

        ui.add_space(30.0);
        section_heading(ui, "Ure\u{0111}aji");
        ui.add_space(10.0);
        let option_width = (ui.available_width() - 12.0) / 2.0;
        ui.horizontal(|ui| {
            device_option(
                ui,
                option_width,
                "Tastatura",
                "Privremeno blokiraj tipke",
                &mut self.keyboard,
                true,
            );
            ui.add_space(12.0);
            device_option(
                ui,
                option_width,
                "Mi\u{0161}",
                "Privremeno blokiraj klikove",
                &mut self.mouse,
                false,
            );
        });

        ui.add_space(26.0);
        section_heading(ui, "Trajanje");
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            for value in [1, 3, 5, 10, 15, 20, 30] {
                let selected = self.minutes == value;
                let button = egui::Button::new(
                    RichText::new(format!("{value} min"))
                        .font(egui::FontId::new(13.0, FontFamily::Name("Inter".into())))
                        .color(if selected { TEXT } else { MUTED })
                        .strong(),
                )
                .fill(if selected { RAISED } else { BG })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { CRIMSON } else { BORDER },
                ))
                .min_size(egui::vec2(68.0, 40.0))
                .corner_radius(egui::CornerRadius::same(4));
                if ui.add(button).clicked() {
                    self.minutes = value;
                }
            }
        });

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.sound,
                "Pusti zvuk kada \u{010D}i\u{0161}\u{0107}enje zavr\u{0161}i",
            );
        });

        if !self.keyboard && !self.mouse {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Izaberi tastaturu, mi\u{0161} ili oba ure\u{0111}aja.")
                    .font(egui::FontId::new(12.0, FontFamily::Name("Inter".into())))
                    .color(WARNING),
            );
        }

        ui.add_space(22.0);
        ui.separator();
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Spremno za \u{010D}i\u{0161}\u{0107}enje")
                        .font(egui::FontId::new(14.0, FontFamily::Name("Manrope".into())))
                        .color(TEXT)
                        .strong(),
                );
                let devices = match (self.keyboard, self.mouse) {
                    (true, true) => "Tastatura i mi\u{0161}",
                    (true, false) => "Samo tastatura",
                    (false, true) => "Samo mi\u{0161}",
                    (false, false) => "Izaberi barem jedan ure\u{0111}aj",
                };
                ui.label(
                    RichText::new(format!("{devices}, {} min", self.minutes))
                        .font(egui::FontId::new(12.0, FontFamily::Name("Inter".into())))
                        .color(if self.keyboard || self.mouse {
                            MUTED
                        } else {
                            WARNING
                        }),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let can_start = self.keyboard || self.mouse;
                let button = egui::Button::new(
                    RichText::new("Zapo\u{010D}ni \u{010D}i\u{0161}\u{0107}enje")
                        .font(egui::FontId::new(15.0, FontFamily::Name("Inter".into())))
                        .strong()
                        .color(BG),
                )
                .fill(TEXT)
                .min_size(egui::vec2(210.0, 48.0))
                .corner_radius(egui::CornerRadius::same(4));
                if ui.add_enabled(can_start, button).clicked() {
                    self.start();
                }
            });
        });
        self.state_message(ui);
    }

    fn running_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("\u{010C}i\u{0161}\u{0107}enje je u toku.")
                .font(egui::FontId::new(30.0, FontFamily::Name("Manrope".into())))
                .color(TEXT)
                .strong(),
        );
        ui.add_space(5.0);
        ui.label(
            RichText::new("Ure\u{0111}aji su privremeno zaklju\u{010D}ani.")
                .font(egui::FontId::new(14.0, FontFamily::Name("Inter".into())))
                .color(MUTED),
        );

        ui.add_space(34.0);
        let remaining = self.remaining();
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("Preostalo")
                    .font(egui::FontId::new(14.0, FontFamily::Name("Inter".into())))
                    .color(MUTED),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(format!("{:02}:{:02}", remaining / 60, remaining % 60))
                    .font(egui::FontId::new(78.0, FontFamily::Name("Manrope".into())))
                    .color(TEXT)
                    .strong(),
            );
            ui.add_space(8.0);
            let progress = if self.total_seconds == 0 {
                0.0
            } else {
                1.0 - remaining as f32 / self.total_seconds as f32
            };
            ui.add(
                egui::ProgressBar::new(progress)
                    .fill(CRIMSON)
                    .corner_radius(egui::CornerRadius::same(1))
                    .desired_height(4.0)
                    .text(""),
            );
        });

        ui.add_space(30.0);
        ui.separator();
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Prekini čišćenje:")
                    .font(egui::FontId::new(14.0, FontFamily::Name("Manrope".into())))
                    .color(TEXT)
                    .strong(),
            );
            ui.add_space(10.0);
            ui.add(
                egui::Button::new(
                    RichText::new("Esc")
                        .font(egui::FontId::new(13.0, FontFamily::Name("Inter".into())))
                        .color(TEXT)
                        .strong(),
                )
                .fill(SURFACE)
                .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(3)),
            );
            ui.label(
                RichText::new("Pritisni Esc, pa klikni lijevim tasterom miša u naredne 2 sekunde.")
                    .font(egui::FontId::new(13.0, FontFamily::Name("Inter".into())))
                    .color(MUTED),
            );
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new("Ili pritisni Ctrl + Alt + F12")
                .font(egui::FontId::new(12.0, FontFamily::Name("Inter".into())))
                .color(LABEL),
        );
    }

    fn state_message(&self, ui: &mut egui::Ui) {
        let (message, color) = match &self.state {
            ScreenState::Finished => (Some("\u{010C}i\u{0161}\u{0107}enje je zavr\u{0161}eno. Ure\u{0111}aji su ponovo aktivni."), POSITIVE),
            ScreenState::Interrupted => (Some("\u{010C}i\u{0161}\u{0107}enje je prekinuto. Ure\u{0111}aji su ponovo aktivni."), WARNING),
            ScreenState::Error(message) => { ui.add_space(10.0); ui.label(RichText::new(message).font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(NEGATIVE)); return; }
            _ => (None, LABEL),
        };
        if let Some(message) = message {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("●")
                        .font(egui::FontId::new(10.0, FontFamily::Name("Inter".into())))
                        .color(color),
                );
                ui.label(
                    RichText::new(message)
                        .font(egui::FontId::new(12.0, FontFamily::Name("Inter".into())))
                        .color(color),
                );
            });
        }
    }
}

fn section_heading(ui: &mut egui::Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .font(egui::FontId::new(18.0, FontFamily::Name("Manrope".into())))
                .color(TEXT)
                .strong(),
        );
    });
}

fn draw_hero_art(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(148.0, 92.0), egui::Sense::hover());
    let painter = ui.painter();
    let board = egui::Rect::from_center_size(rect.center(), egui::vec2(108.0, 60.0));
    painter.rect_filled(board, egui::CornerRadius::same(5), SURFACE);
    painter.rect_stroke(
        board,
        egui::CornerRadius::same(5),
        Stroke::new(1.0_f32, BORDER_STRONG),
        egui::StrokeKind::Inside,
    );
    for row in 0..4 {
        for col in 0..8 {
            let key = egui::Rect::from_min_size(
                egui::pos2(
                    board.left() + 8.0 + col as f32 * 11.5,
                    board.top() + 8.0 + row as f32 * 10.5,
                ),
                egui::vec2(8.0, 6.0),
            );
            let selected = row == 2 && col == 4;
            painter.rect_filled(
                key,
                egui::CornerRadius::same(1),
                if selected {
                    CRIMSON
                } else {
                    Color32::from_rgb(0x55, 0x55, 0x55)
                },
            );
        }
    }
    let spacebar = egui::Rect::from_min_size(
        egui::pos2(board.left() + 36.0, board.bottom() - 7.0),
        egui::vec2(36.0, 2.0),
    );
    painter.rect_filled(spacebar, egui::CornerRadius::same(1), MUTED);
}

fn device_option(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    detail: &str,
    selected: &mut bool,
    keyboard: bool,
) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 78.0), egui::Sense::click());
    if response.clicked() {
        *selected = !*selected;
    }
    let painter = ui.painter();
    let fill = if *selected {
        SURFACE
    } else if response.hovered() {
        RAISED
    } else {
        BG
    };
    painter.rect_filled(rect, egui::CornerRadius::same(3), fill);
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, BORDER),
    );
    if *selected {
        painter.rect_filled(
            egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height())),
            egui::CornerRadius::same(1),
            CRIMSON,
        );
    }
    let icon = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 34.0, rect.center().y),
        egui::vec2(42.0, 42.0),
    );
    if keyboard {
        draw_keyboard_icon(painter, icon, if *selected { TEXT } else { MUTED });
    } else {
        draw_mouse_icon(painter, icon, if *selected { TEXT } else { MUTED });
    }
    let text_left = icon.right() + 13.0;
    painter.text(
        egui::pos2(text_left, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::new(15.0, FontFamily::Name("Manrope".into())),
        TEXT,
    );
    painter.text(
        egui::pos2(text_left, rect.center().y + 14.0),
        egui::Align2::LEFT_CENTER,
        detail,
        egui::FontId::new(11.0, FontFamily::Name("Inter".into())),
        MUTED,
    );
    let box_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 31.0, rect.center().y - 8.0),
        egui::vec2(16.0, 16.0),
    );
    painter.rect_filled(
        box_rect,
        egui::CornerRadius::same(2),
        if *selected { CRIMSON } else { BG },
    );
    painter.rect_stroke(
        box_rect,
        egui::CornerRadius::same(2),
        Stroke::new(1.0_f32, if *selected { CRIMSON } else { BORDER_STRONG }),
        egui::StrokeKind::Inside,
    );
    if *selected {
        painter.line_segment(
            [
                box_rect.left_center() + egui::vec2(4.0, 0.0),
                box_rect.center() + egui::vec2(-1.0, 3.0),
            ],
            Stroke::new(1.5_f32, TEXT),
        );
        painter.line_segment(
            [
                box_rect.center() + egui::vec2(-1.0, 3.0),
                box_rect.right_top() + egui::vec2(-3.0, 4.0),
            ],
            Stroke::new(1.5_f32, TEXT),
        );
    }
}

fn draw_keyboard_icon(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let body = egui::Rect::from_center_size(rect.center(), egui::vec2(31.0, 21.0));
    painter.rect_stroke(
        body,
        egui::CornerRadius::same(3),
        Stroke::new(1.5_f32, color),
        egui::StrokeKind::Inside,
    );
    for row in 0..2 {
        for col in 0..5 {
            let key = egui::Rect::from_min_size(
                egui::pos2(
                    body.left() + 4.0 + col as f32 * 5.0,
                    body.top() + 5.0 + row as f32 * 6.0,
                ),
                egui::vec2(3.0, 2.5),
            );
            painter.rect_filled(key, egui::CornerRadius::same(1), color);
        }
    }
}

fn draw_mouse_icon(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let body = egui::Rect::from_center_size(rect.center(), egui::vec2(19.0, 30.0));
    painter.rect_stroke(
        body,
        egui::CornerRadius::same(8),
        Stroke::new(1.5_f32, color),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            egui::pos2(body.center().x, body.top() + 2.0),
            egui::pos2(body.center().x, body.center().y - 2.0),
        ],
        Stroke::new(1.2_f32, color),
    );
    painter.rect_filled(
        egui::Rect::from_center_size(
            egui::pos2(body.center().x, body.top() + 7.0),
            egui::vec2(2.0, 4.0),
        ),
        egui::CornerRadius::same(1),
        color,
    );
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter.ttf")).into(),
    );
    fonts.font_data.insert(
        "Manrope".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Manrope.ttf")).into(),
    );
    fonts
        .families
        .insert(FontFamily::Name("Inter".into()), vec!["Inter".into()]);
    fonts.families.insert(
        FontFamily::Name("Manrope".into()),
        vec!["Manrope".into(), "Inter".into()],
    );
    ctx.set_fonts(fonts);
}

#[cfg(windows)]
fn run_session(options: SessionOptions, tx: Sender<SessionMessage>) {
    use windows_sys::Win32::{
        Foundation::{LPARAM, WPARAM},
        UI::{
            Input::KeyboardAndMouse::{
                VK_CONTROL, VK_ESCAPE, VK_F12, VK_LCONTROL, VK_LMENU, VK_MENU, VK_RCONTROL,
                VK_RMENU,
            },
            WindowsAndMessaging::{
                CallNextHookEx, DispatchMessageW, PeekMessageW, SetWindowsHookExW,
                TranslateMessage, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, PM_REMOVE,
                WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_SYSKEYDOWN,
                WM_SYSKEYUP,
            },
        },
    };

    unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> isize {
        if code >= 0 {
            let message = wparam as u32;
            let data = *(lparam as *const KBDLLHOOKSTRUCT);
            let is_down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
            let is_up = message == WM_KEYUP || message == WM_SYSKEYUP;
            if data.vkCode == VK_ESCAPE as u32 {
                if is_down {
                    ESC_HELD.store(true, Ordering::SeqCst);
                    ESC_LAST_DOWN.store(data.time, Ordering::SeqCst);
                }
                if is_up {
                    ESC_HELD.store(false, Ordering::SeqCst);
                }
            }
            match data.vkCode {
                key if key == VK_LCONTROL as u32 => CTRL_LEFT_HELD.store(is_down, Ordering::SeqCst),
                key if key == VK_RCONTROL as u32 => {
                    CTRL_RIGHT_HELD.store(is_down, Ordering::SeqCst)
                }
                key if key == VK_CONTROL as u32 => {
                    CTRL_LEFT_HELD.store(is_down, Ordering::SeqCst);
                    CTRL_RIGHT_HELD.store(is_down, Ordering::SeqCst);
                }
                key if key == VK_LMENU as u32 => ALT_LEFT_HELD.store(is_down, Ordering::SeqCst),
                key if key == VK_RMENU as u32 => ALT_RIGHT_HELD.store(is_down, Ordering::SeqCst),
                key if key == VK_MENU as u32 => {
                    ALT_LEFT_HELD.store(is_down, Ordering::SeqCst);
                    ALT_RIGHT_HELD.store(is_down, Ordering::SeqCst);
                }
                _ => {}
            }
            let emergency = data.vkCode == VK_F12 as u32
                && is_down
                && (CTRL_LEFT_HELD.load(Ordering::SeqCst)
                    || CTRL_RIGHT_HELD.load(Ordering::SeqCst))
                && (ALT_LEFT_HELD.load(Ordering::SeqCst) || ALT_RIGHT_HELD.load(Ordering::SeqCst));
            if emergency {
                EMERGENCY_USED.store(true, Ordering::Relaxed);
                STOP.store(true, Ordering::Relaxed);
                return 1;
            }
            if BLOCK_KEYS.load(Ordering::Relaxed) {
                return 1;
            }
            return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }

    unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> isize {
        if code >= 0 {
            if wparam as u32 == WM_LBUTTONDOWN {
                let mouse_data = *(lparam as *const MSLLHOOKSTRUCT);
                let last_esc_down = ESC_LAST_DOWN.load(Ordering::SeqCst);
                let esc_pressed_recently = ESC_HELD.load(Ordering::SeqCst)
                    || (last_esc_down != 0 && mouse_data.time.wrapping_sub(last_esc_down) <= 2_000);
                if esc_pressed_recently {
                    EMERGENCY_USED.store(true, Ordering::SeqCst);
                    STOP.store(true, Ordering::SeqCst);
                    return 1;
                }
            }
            if BLOCK_MOUSE.load(Ordering::Relaxed) {
                let _ = *(lparam as *const MSLLHOOKSTRUCT);
                return 1;
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }
    STOP.store(false, Ordering::SeqCst);
    EMERGENCY_USED.store(false, Ordering::SeqCst);
    ESC_HELD.store(false, Ordering::SeqCst);
    ESC_LAST_DOWN.store(0, Ordering::SeqCst);
    CTRL_LEFT_HELD.store(false, Ordering::SeqCst);
    CTRL_RIGHT_HELD.store(false, Ordering::SeqCst);
    ALT_LEFT_HELD.store(false, Ordering::SeqCst);
    ALT_RIGHT_HELD.store(false, Ordering::SeqCst);
    BLOCK_KEYS.store(false, Ordering::SeqCst);
    BLOCK_MOUSE.store(false, Ordering::SeqCst);

    let keyboard =
        unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), std::ptr::null_mut(), 0) };
    if keyboard.is_null() {
        let _ = tx.send(SessionMessage::Failed(
            "Nije mogu\u{0107}e postaviti pre\u{010D}ice za prekid.\n\u{010C}i\u{0161}\u{0107}enje nije pokrenuto.".into(),
        ));
        return;
    }

    let mouse =
        unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), std::ptr::null_mut(), 0) };
    if mouse.is_null() {
        unsafe {
            UnhookWindowsHookEx(keyboard);
        }
        let _ = tx.send(SessionMessage::Failed(
            "Nije mogu\u{0107}e postaviti obje pre\u{010D}ice za prekid.\n\u{010C}i\u{0161}\u{0107}enje nije pokrenuto.".into(),
        ));
        return;
    }

    BLOCK_KEYS.store(options.keyboard, Ordering::SeqCst);
    BLOCK_MOUSE.store(options.mouse, Ordering::SeqCst);
    let started = Instant::now();
    let _ = tx.send(SessionMessage::Started(started, options.seconds));
    let mut message = unsafe { std::mem::zeroed() };
    while started.elapsed() < Duration::from_secs(options.seconds) && !STOP.load(Ordering::SeqCst) {
        unsafe {
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
    BLOCK_KEYS.store(false, Ordering::SeqCst);
    BLOCK_MOUSE.store(false, Ordering::SeqCst);
    if !keyboard.is_null() {
        unsafe {
            UnhookWindowsHookEx(keyboard);
        }
    }
    if !mouse.is_null() {
        unsafe {
            UnhookWindowsHookEx(mouse);
        }
    }
    ESC_HELD.store(false, Ordering::SeqCst);
    ESC_LAST_DOWN.store(0, Ordering::SeqCst);
    CTRL_LEFT_HELD.store(false, Ordering::SeqCst);
    CTRL_RIGHT_HELD.store(false, Ordering::SeqCst);
    ALT_LEFT_HELD.store(false, Ordering::SeqCst);
    ALT_RIGHT_HELD.store(false, Ordering::SeqCst);
    if STOP.load(Ordering::SeqCst) && EMERGENCY_USED.load(Ordering::SeqCst) {
        let _ = tx.send(SessionMessage::Interrupted);
    } else {
        if options.sound {
            play_end_chime();
        }
        let _ = tx.send(SessionMessage::Finished);
    }
}

#[cfg(not(windows))]
fn run_session(_options: SessionOptions, tx: Sender<SessionMessage>) {
    let _ = tx.send(SessionMessage::Failed(
        "Ova aplikacija radi na Windowsu 10 ili novijem.".into(),
    ));
}

#[cfg(windows)]
fn play_end_chime() {
    use windows_sys::Win32::Media::Audio::PlaySoundW;
    const CHIME: &[u8] = include_bytes!("../assets/cleaning-finished.wav");
    unsafe {
        PlaySoundW(CHIME.as_ptr().cast(), std::ptr::null_mut(), 0x0000_0004);
    }
}

#[cfg(not(windows))]
fn play_end_chime() {}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 640.0])
            .with_min_inner_size([680.0, 600.0])
            .with_title("Paleksi\u{0107} Clean"),
        ..Default::default()
    };
    eframe::run_native(
        "Paleksi\u{0107} Clean",
        options,
        Box::new(|cc| Ok(Box::new(CleanApp::new(cc)))),
    )
}
