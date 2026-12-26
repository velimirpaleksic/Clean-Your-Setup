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
            ui.label(RichText::new("PALEKSI\u{0106}").font(egui::FontId::new(13.0, FontFamily::Name("Manrope".into()))).color(TEXT).strong());
            ui.label(RichText::new("CLEAN").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
            ui.label(RichText::new("\u{25CF}").font(egui::FontId::new(10.0, FontFamily::Name("Inter".into()))).color(CRIMSON));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("WINDOWS UTILITY").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL));
            });
        });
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

        let panel = egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(28)).stroke(Stroke::new(1.0_f32, BORDER));
        egui::CentralPanel::default().frame(panel).show(ctx, |ui| {
            self.draw_brand_header(ui);
            ui.add_space(28.0);
            ui.label(RichText::new("Ocistite tastaturu i mis bez iskopcavanja.")
                .font(egui::FontId::new(22.0, FontFamily::Name("Manrope".into()))).strong().color(TEXT));
            ui.add_space(6.0);
            ui.label(RichText::new("Odaberite sta treba privremeno blokirati i koliko dugo traje ciscenje.")
                .font(egui::FontId::new(14.0, FontFamily::Name("Inter".into()))).color(MUTED));
            ui.add_space(24.0);
            if running { self.running_panel(ui); } else { self.setup_panel(ui); }
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("PALEKSIC CLEAN").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                ui.label(RichText::new("Windows 10 / 11").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Paleksic Studio").font(egui::FontId::new(12.0, FontFamily::Name("Manrope".into()))).color(LABEL));
                });
            });
        });
    }
}

impl CleanApp {
    fn setup_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0_f32, BORDER)).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
            ui.label(RichText::new("POSTAVKE CISCENJA").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                device_option(ui, "Tastatura", "Blokiraj tipke dok brisete tastaturu.", &mut self.keyboard);
                ui.add_space(12.0);
                device_option(ui, "Mis", "Blokiraj klikove, pomjeranje i tockic.", &mut self.mouse);
            });
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("TRAJANJE").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(LABEL).strong());
                ui.add_space(12.0);
                for value in [1, 3, 5, 10, 15, 20, 30] {
                    let selected = self.minutes == value;
                    let fill = if selected { TEXT } else { RAISED };
                    let color = if selected { BG } else { MUTED };
                    let button = egui::Button::new(RichText::new(format!("{value} min")).font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(color))
                        .fill(fill).stroke(Stroke::new(1.0_f32, if selected { TEXT } else { BORDER })).corner_radius(egui::CornerRadius::same(4));
                    if ui.add(button).clicked() { self.minutes = value; }
                }
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                let checked = self.sound;
                ui.add(egui::Checkbox::new(&mut self.sound, "Pusti zvucno upozorenje na kraju"));
                ui.label(RichText::new(if checked { "Ukljuceno" } else { "Iskljuceno" }).font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(if checked { POSITIVE } else { LABEL }));
            });
            ui.add_space(18.0);
            let can_start = self.keyboard || self.mouse;
            let button = egui::Button::new(RichText::new("Zapocni ciscenje").font(egui::FontId::new(14.0, FontFamily::Name("Inter".into()))).strong().color(BG))
                .fill(if can_start { TEXT } else { LABEL }).min_size(egui::vec2(ui.available_width(), 44.0)).corner_radius(4.0);
            if ui.add_enabled(can_start, button).clicked() { self.start(); }
            if !can_start {
                ui.add_space(7.0);
                ui.label(RichText::new("Izaberite tastaturu, mis ili oba uredaja.").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(WARNING));
            }
        });
        self.state_message(ui);
    }

    fn running_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0_f32, BORDER)).inner_margin(egui::Margin::same(22)).show(ui, |ui| {
            ui.label(RichText::new("CISCENJE JE U TOKU").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(CRIMSON).strong());
            ui.add_space(9.0);
            let remaining = self.remaining();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{:02}:{:02}", remaining / 60, remaining % 60)).font(egui::FontId::new(54.0, FontFamily::Name("Inter".into()))).color(TEXT).strong());
                ui.vertical(|ui| {
                    ui.label(RichText::new("Preostalo").font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(MUTED));
                    let devices = match (self.keyboard, self.mouse) {
                        (true, true) => "Tastatura i mis su blokirani",
                        (true, false) => "Tastatura je blokirana",
                        (false, true) => "Mis je blokiran",
                        (false, false) => "Nema blokiranih uredaja",
                    };
                    ui.label(RichText::new(devices).font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(MUTED));
                });
            });
            ui.add_space(12.0);
            let progress = if self.total_seconds == 0 { 0.0 } else { 1.0 - remaining as f32 / self.total_seconds as f32 };
            ui.add(egui::ProgressBar::new(progress).fill(TEXT).corner_radius(egui::CornerRadius::same(2)).desired_height(6.0));
            ui.add_space(14.0);
            egui::Frame::new().fill(RAISED).stroke(Stroke::new(1.0_f32, BORDER)).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.label(RichText::new("PREKID CISCENJA").font(egui::FontId::new(11.0, FontFamily::Name("Inter".into()))).color(WARNING).strong());
                ui.add_space(4.0);
                ui.label(RichText::new("Drzite Esc i kliknite lijevim tasterom misa.").font(egui::FontId::new(14.0, FontFamily::Name("Inter".into()))).color(TEXT).strong());
                ui.label(RichText::new("Ili pritisnite Ctrl + Alt + F12.").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(MUTED));
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Prozor ostaje iznad ostalih aplikacija. Unos se vraca automatski po zavrsetku.").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(MUTED));
        });
    }

    fn state_message(&self, ui: &mut egui::Ui) {
        match &self.state {
            ScreenState::Finished => ui.label(RichText::new("Ciscenje je zavrseno. Tastatura i mis su ponovo aktivni.").font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(POSITIVE)),
            ScreenState::Interrupted => ui.label(RichText::new("Ciscenje je prekinuto. Tastatura i mis su ponovo aktivni.").font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(WARNING)),
            ScreenState::Error(message) => ui.label(RichText::new(message).font(egui::FontId::new(13.0, FontFamily::Name("Inter".into()))).color(NEGATIVE)),
            _ => ui.label(RichText::new("Odaberite samo uredaje koje zelite ocistiti.").font(egui::FontId::new(12.0, FontFamily::Name("Inter".into()))).color(LABEL)),
        };
    }
}
fn device_option(ui: &mut egui::Ui, title: &str, detail: &str, selected: &mut bool) {
    egui::Frame::new().fill(RAISED).stroke(Stroke::new(1.0_f32, BORDER)).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
        ui.set_min_width((ui.available_width() - 34.0) / 2.0);
        ui.horizontal(|ui| {
            ui.checkbox(selected, "");
            ui.label(RichText::new(title).font(egui::FontId::new(15.0, FontFamily::Name("Manrope".into()))).strong().color(TEXT));
        });
        ui.add_space(5.0);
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
            .with_inner_size([760.0, 680.0])
            .with_min_inner_size([680.0, 600.0])
            .with_title("Paleksić Clean — Clean Your Setup"),
        ..Default::default()
    };
    eframe::run_native("Paleksić Clean", options, Box::new(|cc| Ok(Box::new(CleanApp::new(cc)))))
}


