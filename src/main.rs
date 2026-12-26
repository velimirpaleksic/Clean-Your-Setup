#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};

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
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("PALEKSI\u{0106}").font(egui::FontId::new(15.0, FontFamily::Name("Manrope".into()))).color(TEXT).strong());
                ui.label(RichText::new("CLEAN").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("WINDOWS UTILITY").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL));
            });
        });
    }

    fn draw_brand_mark(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(4), RAISED);
        let key_w = 4.0;
        let key_h = 3.0;
        let gap = 2.0;
        for (row, count) in [4, 4, 3].iter().enumerate() {
            let y = rect.top() + 7.0 + row as f32 * 6.0;
            let row_w = *count as f32 * key_w + (*count as f32 - 1.0) * gap;
            let x = rect.center().x - row_w / 2.0;
            for col in 0..*count {
                let key = egui::Rect::from_min_size(
                    egui::pos2(x + col as f32 * (key_w + gap), y),
                    egui::vec2(key_w, key_h),
                );
                painter.rect_filled(key, egui::CornerRadius::same(1), TEXT);
            }
        }
        painter.circle_filled(egui::pos2(rect.right() - 5.0, rect.bottom() - 5.0), 2.4, CRIMSON);
    }
}

impl eframe::App for CleanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_messages();
        let running = self.state == ScreenState::Running;
        if running != self.topmost {
            let level = if running { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            if running { ctx.send_viewport_cmd(egui::ViewportCommand::Focus); }
            self.topmost = running;
        }
        if running { ctx.request_repaint_after(Duration::from_millis(200)); }

        let frame = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin::same(22))
            .stroke(Stroke::new(1.0_f32, BORDER));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            self.draw_brand_header(ui);
            ui.add_space(16.0);
            let (title, description) = if running {
                ("C\u{010D}i\u{0161}\u{0107}enje je u toku", "Ure\u{0111}aje mo\u{017E}e\u{0161} ponovo koristiti kada zavr\u{0161}i ili prekine\u{0161} sesiju.")
            } else {
                ("O\u{010D}istite tastaturu i mi\u{0161}.", "Izaberite ure\u{0111}aje i trajanje \u{010D}i\u{0161}\u{0107}enja.")
            };
            ui.label(RichText::new(title).font(egui::FontId::new(24.0, FontFamily::Name("Manrope".into()))).strong().color(TEXT));
            ui.add_space(4.0);
            ui.label(RichText::new(description).font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(MUTED));
            ui.add_space(18.0);

            if running { self.running_panel(ui); } else { self.setup_panel(ui); }

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("PALEKSI\u{0106} CLEAN").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Windows 10 / 11").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL));
                });
            });
        });
    }
}

impl CleanApp {
    fn setup_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.label(RichText::new("URE\u{0110}AJI").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                ui.add_space(9.0);
                let tile_width = (ui.available_width() - 10.0) / 2.0;
                ui.horizontal(|ui| {
                    device_option(ui, tile_width, "Tastatura", "Blokira tipke tokom \u{010D}i\u{0161}\u{0107}enja.", &mut self.keyboard);
                    ui.add_space(10.0);
                    device_option(ui, tile_width, "Mi\u{0161}", "Blokira klikove i pomjeranje.", &mut self.mouse);
                });
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TRAJANJE").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                    ui.add_space(8.0);
                    for value in [1, 3, 5, 10, 15, 20, 30] {
                        let selected = self.minutes == value;
                        let fill = if selected { TEXT } else { RAISED };
                        let color = if selected { BG } else { MUTED };
                        let button = egui::Button::new(RichText::new(format!("{value} min")).font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(color))
                            .fill(fill)
                            .stroke(Stroke::new(1.0_f32, if selected { TEXT } else { BORDER }))
                            .min_size(egui::vec2(48.0, 30.0))
                            .corner_radius(egui::CornerRadius::same(4));
                        if ui.add(button).clicked() { self.minutes = value; }
                    }
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let checked = self.sound;
                    ui.add(egui::Checkbox::new(&mut self.sound, "Zvu\u{010D}no upozorenje po zavr\u{0161}etku"));
                    ui.label(RichText::new(if checked { "Uklju\u{010D}eno" } else { "Isklju\u{010D}eno" }).font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(if checked { POSITIVE } else { LABEL }));
                });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Unos se vra\u{0107}a automatski po zavr\u{0161}etku.").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_start = self.keyboard || self.mouse;
                        let button = egui::Button::new(RichText::new("Zapo\u{010D}ni \u{010D}i\u{0161}\u{0107}enje").font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).strong().color(BG))
                            .fill(if can_start { TEXT } else { LABEL })
                            .min_size(egui::vec2(176.0, 36.0))
                            .corner_radius(egui::CornerRadius::same(4));
                        if ui.add_enabled(can_start, button).clicked() { self.start(); }
                    });
                });
                if !self.keyboard && !self.mouse {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Izaberite tastaturu, mi\u{0161} ili oba ure\u{0111}aja.").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(WARNING));
                }
            });
        self.state_message(ui);
    }

    fn running_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("PREOSTALO").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                        let remaining = self.remaining();
                        ui.label(RichText::new(format!("{:02}:{:02}", remaining / 60, remaining % 60)).font(egui::FontId::new(42.0, FontFamily::Name("Manrope".into()))).color(TEXT).strong());
                    });
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("BLOKIRANI URE\u{0110}AJI").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                        let devices = match (self.keyboard, self.mouse) {
                            (true, true) => "Tastatura i mi\u{0161}",
                            (true, false) => "Tastatura",
                            (false, true) => "Mi\u{0161}",
                            (false, false) => "Nijedan ure\u{0111}aj",
                        };
                        ui.label(RichText::new(devices).font(egui::FontId::new(14.0, FontFamily::Name("Inter".into()))).color(TEXT).strong());
                        ui.label(RichText::new("Prozor je uvijek iznad ostalih.").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(MUTED));
                    });
                });
                ui.add_space(10.0);
                let remaining = self.remaining();
                let progress = if self.total_seconds == 0 { 0.0 } else { 1.0 - remaining as f32 / self.total_seconds as f32 };
                ui.add(egui::ProgressBar::new(progress).fill(TEXT).corner_radius(egui::CornerRadius::same(2)).desired_height(4.0).text(""));
                ui.add_space(14.0);
                egui::Frame::new()
                    .fill(RAISED)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.label(RichText::new("PREKID \u{010C}I\u{0160}\u{0106}ENJA").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(WARNING).strong());
                        ui.add_space(4.0);
                        ui.label(RichText::new("Dr\u{017E}ite Esc i kliknite lijevim tasterom mi\u{0161}a.").font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(TEXT).strong());
                        ui.label(RichText::new("Ili pritisnite Ctrl + Alt + F12.").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(MUTED));
                    });
            });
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
                ui.label(RichText::new("●").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(color));
                ui.label(RichText::new(message).font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(color));
            });
        }
    }
}

fn device_option(ui: &mut egui::Ui, width: f32, title: &str, detail: &str, selected: &mut bool) {
    let fill = if *selected { RAISED } else { SURFACE };
    let border = if *selected { BORDER_STRONG } else { BORDER };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(width - 22.0);
            ui.horizontal(|ui| {
                ui.checkbox(selected, "");
                ui.label(RichText::new(title).font(egui::FontId::new(13.0, FontFamily::Name("Manrope".into()))).strong().color(TEXT));
            });
            ui.add_space(3.0);
            ui.label(RichText::new(detail).font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(MUTED));
        });
}
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("Inter".to_owned(), FontData::from_static(include_bytes!("../assets/fonts/Inter.ttf")).into());
    fonts.font_data.insert("Manrope".to_owned(), FontData::from_static(include_bytes!("../assets/fonts/Manrope.ttf")).into());
    fonts.families.insert(FontFamily::Name("Inter".into()), vec!["Inter".into()]);
    fonts.families.insert(FontFamily::Name("Manrope".into()), vec!["Manrope".into(), "Inter".into()]);
    ctx.set_fonts(fonts);
}

#[cfg(windows)]
fn run_session(options: SessionOptions, tx: Sender<SessionMessage>) {
    use windows_sys::Win32::{
        Foundation::{LPARAM, WPARAM},
        UI::{
            Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_F12, VK_MENU},
            WindowsAndMessaging::{
                CallNextHookEx, DispatchMessageW, PeekMessageW, SetWindowsHookExW,
                TranslateMessage, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT,
                WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
                WM_LBUTTONDOWN, PM_REMOVE,
            },
        },
    };

    unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> isize {
        if code >= 0 {
            let message = wparam as u32;
            let data = *(lparam as *const KBDLLHOOKSTRUCT);
            if data.vkCode == VK_ESCAPE as u32 {
                if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                    ESC_HELD.store(true, Ordering::SeqCst);
                } else if message == WM_KEYUP || message == WM_SYSKEYUP {
                    ESC_HELD.store(false, Ordering::SeqCst);
                }
            }
            let emergency = BLOCK_KEYS.load(Ordering::Relaxed)
                && data.vkCode == VK_F12 as u32
                && (message == WM_KEYDOWN || message == WM_SYSKEYDOWN)
                && GetAsyncKeyState(VK_CONTROL as i32) < 0
                && GetAsyncKeyState(VK_MENU as i32) < 0;
            if emergency {
                EMERGENCY_USED.store(true, Ordering::Relaxed);
                STOP.store(true, Ordering::Relaxed);
                return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
            }
            if BLOCK_KEYS.load(Ordering::Relaxed) { return 1; }
            return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }

    unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> isize {
        if code >= 0 {
            if wparam as u32 == WM_LBUTTONDOWN && ESC_HELD.load(Ordering::SeqCst) {
                EMERGENCY_USED.store(true, Ordering::SeqCst);
                STOP.store(true, Ordering::SeqCst);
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
    BLOCK_KEYS.store(options.keyboard, Ordering::SeqCst);
    BLOCK_MOUSE.store(options.mouse, Ordering::SeqCst);
    let keyboard = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), std::ptr::null_mut(), 0) };
    if options.keyboard && keyboard.is_null() {
        BLOCK_KEYS.store(false, Ordering::SeqCst);
        BLOCK_MOUSE.store(false, Ordering::SeqCst);
        let _ = tx.send(SessionMessage::Failed("Nije moguće privremeno blokirati tastaturu.".into()));
        return;
    }
    let mouse = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), std::ptr::null_mut(), 0) };
    if options.mouse && mouse.is_null() {
        BLOCK_KEYS.store(false, Ordering::SeqCst);
        BLOCK_MOUSE.store(false, Ordering::SeqCst);
        if !keyboard.is_null() { unsafe { UnhookWindowsHookEx(keyboard); } }
        let _ = tx.send(SessionMessage::Failed("Nije moguće privremeno blokirati miš.".into()));
        return;
    }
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
    if !keyboard.is_null() { unsafe { UnhookWindowsHookEx(keyboard); } }
    if !mouse.is_null() { unsafe { UnhookWindowsHookEx(mouse); } }
    if STOP.load(Ordering::SeqCst) && EMERGENCY_USED.load(Ordering::SeqCst) {
        let _ = tx.send(SessionMessage::Interrupted);
    } else {
        if options.sound { play_end_chime(); }
        let _ = tx.send(SessionMessage::Finished);
    }
}

#[cfg(not(windows))]
fn run_session(_options: SessionOptions, tx: Sender<SessionMessage>) {
    let _ = tx.send(SessionMessage::Failed("Ova aplikacija radi na Windowsu 10 ili novijem.".into()));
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
            .with_inner_size([640.0, 560.0])
            .with_min_inner_size([560.0, 500.0])
            .with_title("Paleksi\u{0107} Clean"),
        ..Default::default()
    };
    eframe::run_native("Paleksi\u{0107} Clean", options, Box::new(|cc| Ok(Box::new(CleanApp::new(cc)))))
}



