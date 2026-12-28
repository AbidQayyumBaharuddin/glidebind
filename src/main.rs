// SPDX-License-Identifier: AGPL-3.0-only
#![cfg_attr(not(test), windows_subsystem = "windows")]
mod drivers;
use drivers::mchose as device;
mod layout;
mod paint;
mod platform;
use drivers::{Edit, Job, State};
use layout::{Action, Layout, View};
use paint::{Frame, Renderer, Style};
use platform::*;
use std::{
    collections::BTreeMap,
    mem::zeroed,
    ptr::{null, null_mut},
    sync::mpsc::{channel, Receiver, Sender},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Threading::*},
        UI::{Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const REPLY: u32 = WM_APP + 11;
const BLUR: u32 = WM_APP + 12;
const FOCUS: u32 = WM_APP + 13;
const SHOW: u32 = WM_APP + 14;
const EXIT: u32 = WM_APP + 15;
const PAINT: u32 = WM_APP + 16;
const THEME: u32 = WM_APP + 17;
const TRAY_EVENT: u32 = WM_APP + 20;
const RESTORE_ICON: u32 = WM_APP + 21;
const CALLBACK: u32 = WM_APP + 1;
const CLASS: *const u16 = w!("GlideBindRust");
struct Reply {
    external: Option<(u32, Option<u8>)>,
    devices: Option<Vec<drivers::catalog::Row>>,
    job: Job,
    result: drivers::Result<State>,
    original: Option<u8>,
}
// The worker owns all configuration traffic. The UI sees owned snapshots only.
fn worker(hwnd: usize) -> (Sender<Job>, Receiver<Reply>) {
    let (tx, rx) = channel();
    let (back, results) = channel();
    std::thread::spawn(move || {
        while let Ok(job) = rx.recv() {
            let mut original = None;
            let key = if matches!(job, Job::Battery) {
                tray_source()
            } else {
                0
            };
            let external = (key != 0).then(|| (key, drivers::tray_reading(key)));
            let result = if external.is_some() {
                Err("External battery")
            } else {
                drivers::execute(&job, &mut original)
            };
            let devices = matches!(job, Job::Scan).then(|| drivers::scan(result.as_ref().ok()));
            if back
                .send(Reply {
                    external,
                    devices,
                    job,
                    result,
                    original,
                })
                .is_err()
            {
                break;
            }
            unsafe {
                PostMessageW(hwnd as HWND, REPLY, 0, 0);
            }
        }
    });
    (tx, results)
}
unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let h = FindWindowW(CLASS, null());
    if !h.is_null() {
        PostMessageW(h, FOCUS, 0, 0);
    }
}
// No references to App cross the callback boundary. Modal dialogs may pump messages.
unsafe extern "system" fn proc(h: HWND, m: u32, a: usize, b: isize) -> isize {
    // Explorer can send notifications directly, bypassing GetMessage.
    // Queue a distinct event so modal message loops cannot recursively relay it.
    let event = match m {
        CALLBACK => {
            PostMessageW(h, TRAY_EVENT, a, b);
            return 0;
        }
        x if x >= 0xc000 && x == RegisterWindowMessageW(w!("TaskbarCreated")) => RESTORE_ICON,
        WM_PAINT => {
            ValidateRect(h, null());
            PAINT
        }
        WM_ERASEBKGND => return 1,
        WM_ACTIVATE if a & 65535 == 0 => BLUR,
        WM_CLOSE => WM_APP + 19,
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED => THEME,
        WM_ENDSESSION if a != 0 => EXIT,
        _ => return DefWindowProcW(h, m, a, b),
    };
    PostMessageW(h, event, 0, 0);
    0
}
struct App {
    h: HWND,
    tx: Sender<Job>,
    rx: Receiver<Reply>,
    released_startup_pages: bool,
    busy: bool,
    writing: bool,
    queued: Option<Job>,
    view: View,
    layout: Layout,
    style: Style,
    renderer: Option<Renderer>,
    scale: f32,
    scroll: f32,
    limit: f32,
    hover: Option<usize>,
    focus: Option<usize>,
    pressed: Option<usize>,
    warned: bool,
    level: Option<u8>,
    misses: u8,
    rules: BTreeMap<String, u8>,
    hook: HWINEVENTHOOK,
    base: Option<u8>,
    active: Option<u8>,
    retries: u8,
    exiting: bool,
}
impl App {
    unsafe fn new(h: HWND) -> Self {
        let (tx, rx) = worker(h as usize);
        let mut a = Self::with_channels(h, tx, rx);
        tray(h, None, a.style.accent, true, false);
        SetTimer(h, 1, 300000, None);
        a.load_rules();
        a
    }
    unsafe fn with_channels(h: HWND, tx: Sender<Job>, rx: Receiver<Reply>) -> Self {
        Self {
            h,
            tx,
            rx,
            released_startup_pages: false,
            busy: false,
            writing: false,
            queued: None,
            view: View {
                tray_source: tray_source(),
                side: 3,
                ..View::default()
            },
            layout: Layout::default(),
            style: style(),
            renderer: None,
            scale: GetDpiForWindow(h) as f32 / 96.,
            scroll: 0.,
            limit: 0.,
            hover: None,
            focus: None,
            pressed: None,
            warned: false,
            level: None,
            misses: 0,
            rules: BTreeMap::new(),
            hook: null_mut(),
            base: None,
            active: None,
            retries: 0,
            exiting: false,
        }
    }
    fn visible(&self) -> bool {
        self.renderer.is_some()
    }
    fn start(&mut self, job: Job) {
        if self.busy {
            if job.write() || self.queued.is_none() {
                self.queued = Some(job)
            }
            return;
        }
        self.writing = job.write();
        self.busy = self.tx.send(job).is_ok();
    }
    unsafe fn load_rules(&mut self) {
        self.rules = rules();
        if !self.rules.is_empty() && self.hook.is_null() {
            self.hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                null_mut(),
                Some(changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
        }
        if self.rules.is_empty() && !self.hook.is_null() {
            UnhookWinEvent(self.hook);
            self.hook = null_mut();
        }
        if !self.rules.is_empty() || self.base.is_some() {
            self.schedule(700)
        }
    }
    unsafe fn schedule(&self, delay: u32) {
        SetTimer(self.h, 2, delay, None);
    }
    unsafe fn automatic(&mut self) {
        if self.visible() {
            return;
        }
        if self.busy {
            self.schedule(1000);
            return;
        }
        let Some(path) = foreground() else { return };
        let target = self.rules.get(&path).copied();
        if target != self.active || self.retries > 0 || target.is_none() && self.base.is_some() {
            if let Some(slot) = target.or(self.base) {
                self.start(Job::Auto(slot))
            }
        }
    }
    unsafe fn reply(&mut self) {
        let Ok(Reply {
            external,
            devices,
            job,
            result,
            original,
        }) = self.rx.try_recv()
        else {
            return;
        };
        self.busy = false;
        self.writing = false;
        let key = self.view.tray_source;
        let reading = if key == 0 {
            if external.is_some() {
                None
            } else if let Ok(s) = result {
                Some(Some(s.battery))
            } else if matches!(job, Job::Battery) {
                Some(None)
            } else {
                None
            }
        } else if let Some(rows) = devices.as_ref() {
            Some(
                rows.iter()
                    .find(|r| r.source == key)
                    .and_then(|r| r.percent),
            )
        } else {
            external.filter(|(k, _)| *k == key).map(|(_, n)| n)
        };
        if let Some(level) = reading {
            if self.level != level {
                self.level = level;
                tray(
                    self.h,
                    self.level,
                    self.style.accent,
                    false,
                    alert(&mut self.warned, self.level),
                );
            }
        }
        if let Job::Auto(slot) = job {
            if self.base.is_none() {
                self.base = original;
            }
            if result.is_ok() {
                self.retries = 0;
                if Some(slot) == self.base {
                    self.active = None;
                    self.base = None;
                } else {
                    self.active = Some(slot);
                }
            } else if self.retries < 3 && !self.exiting {
                self.retries += 1;
                self.schedule(2300);
            } else {
                self.retries = 0;
                if self.exiting {
                    msg(self.h,"GlideBind","Could not verify the original slot. Wake the mouse and check its active profile.",false);
                    self.base = None;
                }
            }
        }
        if let Some(rows) = devices {
            if self.visible() && self.view.page == 4 {
                self.view.devices = rows;
                self.view.state = result.ok();
                self.view.note = "Scan complete".into();
                self.layout();
            }
        } else if self.visible()
            && !matches!(job, Job::Battery | Job::Auto(_))
            && self.view.page != 4
        {
            let poll = matches!(job, Job::Read) && self.view.state.is_some();
            let skip = poll && (!matches!(self.view.page, 0 | 3) || self.queued.is_some());
            if !skip {
                let changed = match result {
                    Ok(s) => {
                        self.misses = 0;
                        let unchanged = matches!(job, Job::Read) && self.view.state == Some(s);
                        self.view.state = Some(s);
                        if !unchanged {
                            let i = s.firmware;
                            self.view.note = match job {
                                Job::Save(_) => "Backup saved and verified".into(),
                                Job::Restore(..) => "Restore verified".into(),
                                Job::Edit(..) => "Change verified".into(),
                                _ if !s.supported() => "Read-only firmware".into(),
                                _ => format!("Firmware {}.{}.{}.{}", i[0], i[1], i[2], i[3]),
                            };
                        }
                        !unchanged
                    }
                    Err(e) => {
                        self.misses = self.misses.saturating_add(1);
                        if poll && self.misses < 3 {
                            false
                        } else {
                            self.view.state = None;
                            self.view.page = 0;
                            self.view.note = e.into();
                            if job.write() {
                                msg(self.h, "GlideBind", e, false);
                            }
                            true
                        }
                    }
                };
                if changed {
                    self.layout();
                }
            }
        }
        if self.exiting {
            self.exit();
            return;
        }
        if let Some(next) = self.queued.take() {
            self.start(next)
        }
    }
    unsafe fn open(&mut self) {
        if self.visible() {
            self.hide();
            return;
        }
        KillTimer(self.h, IDLE_RELEASE);
        self.start(Job::Read);
        self.renderer = Renderer::init();
        if !self.visible() {
            return;
        }
        self.view = View {
            tray_source: tray_source(),
            note: "Reading receiver...".into(),
            side: 3,
            ..View::default()
        };
        self.style = style();
        glass(self.h, &mut self.style);
        self.scroll = 0.;
        self.layout();
        ShowWindow(self.h, SW_SHOW);
        SetForegroundWindow(self.h);
        SetTimer(self.h, 3, 1500, None);
    }
    unsafe fn hide(&mut self) {
        if !self.visible() {
            return;
        }
        KillTimer(self.h, 3);
        ShowWindow(self.h, SW_HIDE);
        if self.style.glass {
            set_glass(self.h, &mut self.style, false);
        }
        if !self.exiting && !self.released_startup_pages {
            SetTimer(self.h, IDLE_RELEASE, 1500, None);
        }
        self.renderer = None;
        self.layout = Layout::default();
        self.view = View {
            tray_source: self.view.tray_source,
            ..View::default()
        };
        if matches!(self.queued, Some(Job::Read | Job::Scan)) {
            self.queued = None
        }
        if !self.rules.is_empty() || self.base.is_some() {
            self.schedule(700)
        }
    }
    unsafe fn exit(&mut self) {
        self.exiting = true;
        self.hide();
        if self.busy {
            return;
        }
        if let Some(slot) = self.base {
            self.start(Job::Auto(slot));
            return;
        }
        if !self.hook.is_null() {
            UnhookWinEvent(self.hook);
        }
        remove(self.h);
        PostQuitMessage(0);
    }
    unsafe fn layout(&mut self) {
        self.layout = Layout::new(
            &self.view,
            self.style.theme,
            self.style.custom,
            self.style.accent,
        );
        self.focus = None;
        self.hover = None;
        self.pressed = None;
        let mut a: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut a as *mut RECT).cast(), 0);
        let margin = (12. * self.scale) as i32;
        let w = (386. * self.scale).round() as i32;
        let h = ((self.layout.h * self.scale).ceil() as i32).min(a.bottom - a.top - margin * 2);
        self.limit = (self.layout.h - h as f32 / self.scale).max(0.);
        self.scroll = self.scroll.min(self.limit);
        SetWindowPos(
            self.h,
            HWND_TOPMOST,
            a.right - w - margin,
            a.bottom - h - margin,
            w,
            h,
            SWP_NOACTIVATE,
        );
        self.paint();
    }
    unsafe fn paint(&self) {
        if let Some(r) = &self.renderer {
            r.draw(
                self.h,
                Frame {
                    layout: &self.layout,
                    style: self.style,
                    scale: self.scale,
                    scroll: self.scroll,
                    hover: self.hover,
                    focus: self.focus,
                },
            );
        }
    }
    unsafe fn theme(&mut self) {
        self.style = style();
        tray(self.h, self.level, self.style.accent, false, false);
        if self.visible() {
            glass(self.h, &mut self.style);
            self.layout();
        }
    }
    unsafe fn operation(&mut self, job: Job) {
        self.view.note = if matches!(job, Job::Save(_)) {
            "Saving backup..."
        } else {
            "Applying and checking..."
        }
        .into();
        self.start(job);
        self.layout();
    }
    unsafe fn click(&mut self, i: usize, x: Option<f32>) {
        if self.writing || self.queued.as_ref().is_some_and(Job::write) {
            return;
        }
        let Some(item) = self.layout.items.get(i) else {
            return;
        };
        let mut action = item.action.clone();
        if item.kind == 6 {
            if let (Some(x), Action::Change(Edit::LevelDpi(_, v))) = (x, &mut action) {
                *v = layout::track_value((x - item.x - 10.) / 130.);
            } else {
                return;
            }
        }
        let state = self.view.state;
        use Action::*;
        match action {
            Change(edit) => {
                if let Some(s) = state {
                    self.operation(Job::Edit(s.revision, edit));
                }
                return;
            }
            Hide => {
                self.hide();
                return;
            }
            Refresh | Page(4) if self.view.page == 4 || action == Page(4) => {
                self.scroll = 0.;
                self.view.page = 4;
                self.view.note = "Scanning...".into();
                self.view.devices.clear();
                self.start(Job::Scan);
            }
            Refresh => {
                self.view.state = Option::None;
                self.view.note = "Reading receiver...".into();
                self.start(Job::Read);
            }
            Backup => {
                if let Some(s) = state {
                    self.operation(Job::Save(s.revision))
                }
                return;
            }
            Restore => {
                if let Some(s) = state {
                    if let Some(file) = pick(self.h, FileKind::Backup) {
                        let prompt = format!(
                            "Replace profile {} with {}?\nA verified backup will be saved first.",
                            s.slot + 1,
                            file.file_name().unwrap_or_default().to_string_lossy()
                        );
                        if msg(self.h, "Restore settings", &prompt, true) {
                            self.operation(Job::Restore(s.revision, file));
                        }
                    }
                }
                return;
            }
            TraySource(key) => {
                let value = if key == 0 {
                    state.map(|s| s.battery)
                } else {
                    let Some(n) = self
                        .view
                        .devices
                        .iter()
                        .find(|r| r.source == key)
                        .and_then(|r| r.percent)
                    else {
                        return;
                    };
                    Some(n)
                };
                if !pref("TraySource", key) {
                    self.view.note = "Cannot save tray source".into()
                } else {
                    self.view.tray_source = key;
                    self.level = value;
                    self.warned = false;
                    tray(self.h, value, self.style.accent, false, false);
                    self.view.note = "Tray source saved".into();
                }
            }
            Report => {
                let text = report(state);
                if msg(
                    self.h,
                    "GlideBind diagnostics",
                    &format!("{text}\nSave this report locally?"),
                    true,
                ) {
                    if let Some(file) = pick(self.h, FileKind::Report) {
                        if std::fs::write(file, text).is_err() {
                            msg(self.h, "GlideBind", "Could not save diagnostics", false);
                        }
                    }
                }
                return;
            }
            Custom => {
                self.view.previous = self.view.page;
                self.view.page = 5;
                self.view.colour = self.style.accent;
                self.scroll = 0.;
            }
            DiscardColour => {
                self.view.page = self.view.previous;
                self.scroll = 0.;
            }
            Swatch(rgb) => {
                self.view.colour = rgb;
                self.update_picker(i);
                return;
            }
            Channel(n) => {
                if let Some(x) = x {
                    let value = ((x - item.x - 66.) * 255. / 220.).round().clamp(0., 255.) as u32;
                    self.channel(i, n, value);
                }
                return;
            }
            Theme(_) | System | SaveColour => {
                let ok = match action {
                    Theme(n) => pref("Theme", n),
                    System => pref("Accent", u32::MAX),
                    _ => pref("Accent", paint::swap(self.view.colour)),
                };
                if !ok {
                    msg(
                        self.h,
                        "GlideBind",
                        "Could not save appearance settings",
                        false,
                    );
                }
                if ok && action == SaveColour {
                    self.view.page = self.view.previous;
                    self.scroll = 0.;
                }
                self.theme();
                return;
            }
            Page(n) => {
                self.scroll = 0.;
                if self.view.page == 4 {
                    self.view.state = Option::None;
                    self.view.note = "Reading receiver...".into();
                    self.start(Job::Read);
                }
                self.view.page = n;
            }
            Side(n) => self.view.side = n,
            Mod(n) => self.view.mods ^= n,
            Functions(f) => self.view.functions = f,
            None => return,
        }
        self.layout();
    }
    unsafe fn context(&mut self) {
        self.hide();
        let id = menu(self.h, &self.rules);
        let ok = match id {
            1 => {
                self.open();
                return;
            }
            2 => toggle_start(),
            3 => {
                self.exit();
                return;
            }
            4 => {
                msg(self.h,"About GlideBind",concat!("GlideBind ",env!("CARGO_PKG_VERSION"),"\nIndependent Windows mouse utility\n\nAGPL-3.0-only. See LICENSE for redistribution terms. No warranty. Protocol research by OpenMouse."),false);
                return;
            }
            11..=13 => {
                if let Some(file) = pick(self.h, FileKind::App) {
                    rule(&file.to_string_lossy(), Some(id as u32 - 10))
                } else {
                    return;
                }
            }
            100.. => self
                .rules
                .keys()
                .nth((id - 100) as usize)
                .is_some_and(|key| rule(key, None)),
            _ => return,
        };
        if !ok {
            msg(self.h, "GlideBind", "Unable to update preferences", false);
        }
        self.load_rules();
    }
    unsafe fn update_picker(&mut self, i: usize) {
        self.layout = Layout::new(
            &self.view,
            self.style.theme,
            self.style.custom,
            self.style.accent,
        );
        self.focus = Some(i);
        self.paint()
    }
    unsafe fn channel(&mut self, i: usize, n: u8, value: u32) {
        self.view.colour = (self.view.colour & !(255 << n)) | (value << n);
        self.update_picker(i)
    }
    unsafe fn key(&mut self, k: u16) {
        if self.view.page == 5 {
            if k == VK_ESCAPE {
                self.view.page = self.view.previous;
                self.scroll = 0.;
                self.layout();
                return;
            }
            if let Some(i) = self.focus {
                if let Action::Channel(n) = self.layout.items[i].action {
                    let val = ((self.view.colour >> n) & 255) as i32;
                    if matches!(k, VK_LEFT | VK_RIGHT) {
                        self.channel(
                            i,
                            n,
                            (val + if k == VK_LEFT { -1 } else { 1 }).clamp(0, 255) as u32,
                        );
                        return;
                    }
                }
            }
        }
        match k {
            VK_ESCAPE => self.hide(),
            VK_RETURN | VK_SPACE => {
                if let Some(i) = self.focus {
                    self.click(i, None)
                }
            }
            VK_TAB => {
                let backwards = GetKeyState(VK_SHIFT as i32) < 0;
                let n = self.layout.items.len();
                let mut i = self
                    .focus
                    .unwrap_or(if backwards { 0 } else { n.saturating_sub(1) });
                for _ in 0..n {
                    i = if backwards {
                        (i + n - 1) % n
                    } else {
                        (i + 1) % n
                    };
                    let b = &self.layout.items[i];
                    if b.active() && b.kind != 6 {
                        self.focus = Some(i);
                        self.scroll =
                            (b.y + b.h + 12. - (self.layout.h - self.limit)).clamp(0., self.limit);
                        self.paint();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    unsafe fn event(&mut self, m: MSG, restart: u32) {
        if self.busy && m.message != REPLY {
            self.reply();
        }
        let (id, a, b) = (m.message, m.wParam, m.lParam);
        if self.exiting && id != REPLY {
            return;
        }
        match id {
            CALLBACK | TRAY_EVENT => match b as u32 {
                WM_LBUTTONUP => self.open(),
                WM_RBUTTONUP => self.context(),
                _ => {}
            },
            REPLY => self.reply(),
            SHOW => self.open(),
            EXIT => self.exit(),
            THEME => self.theme(),
            PAINT => self.paint(),
            x if x == WM_APP + 19 => self.hide(),
            BLUR => {
                if GetForegroundWindow() != self.h {
                    self.hide()
                }
            }
            FOCUS => {
                self.retries = 0;
                self.schedule(700)
            }
            WM_TIMER => match a {
                1 if !self.busy => self.start(Job::Battery),
                IDLE_RELEASE if !self.busy => {
                    KillTimer(self.h, IDLE_RELEASE);
                    if !self.visible() && !self.released_startup_pages {
                        // Reclaim startup pages once, then keep frequently used pages warm.
                        // This changes residency, not the private commit or working set limits.
                        self.released_startup_pages = true;
                        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                    }
                }
                2 => {
                    KillTimer(self.h, 2);
                    self.automatic()
                }
                3 if self.visible() && !self.busy && matches!(self.view.page, 0 | 3) => {
                    self.start(Job::Read)
                }
                _ => {}
            },
            WM_KEYDOWN => self.key(a as u16),
            WM_MOUSEWHEEL => {
                self.scroll =
                    (self.scroll - ((a >> 16) as i16).signum() as f32 * 60.).clamp(0., self.limit);
                self.paint();
            }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                let x = b as i16 as f32 / self.scale;
                let y = (b >> 16) as i16 as f32 / self.scale + self.scroll;
                let hit = self.layout.items.iter().position(|it| {
                    // Exclude the numeric label on both press and release.
                    let width = if it.kind == 6 { 146. } else { it.w };
                    it.active() && x >= it.x && x < it.x + width && y >= it.y && y < it.y + it.h
                });
                if id == WM_MOUSEMOVE && a & 1 != 0 && self.view.page == 5 {
                    if let Some(i) = self.pressed {
                        if matches!(self.layout.items[i].action, Action::Channel(_)) {
                            self.click(i, Some(x));
                            return;
                        }
                    }
                }
                if id == WM_LBUTTONDOWN {
                    self.pressed = hit;
                }
                if id == WM_LBUTTONUP && self.pressed.take() == hit {
                    if let Some(i) = hit {
                        self.click(i, Some(x));
                        return;
                    }
                }
                if self.hover != hit {
                    self.hover = hit;
                    self.paint();
                }
                SetCursor(LoadCursorW(
                    null_mut(),
                    if hit.is_some() { IDC_HAND } else { IDC_ARROW },
                ));
            }
            _ if id == RESTORE_ICON || id == restart => {
                tray(self.h, self.level, self.style.accent, true, false)
            }
            _ => {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
const IDLE_RELEASE: usize = 4;
fn main() {
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
        SetProcessDPIAware();
        let tray_only = std::env::args_os().any(|s| s == "--tray");
        let mutex = CreateMutexW(null(), 1, w!("Local\\MHelperA7V2"));
        if mutex.is_null() {
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // A repeated sign-in launch must not toggle an existing panel.
            if tray_only {
                CloseHandle(mutex);
                return;
            }
            let h = FindWindowW(CLASS, null());
            if !h.is_null() {
                PostMessageW(h, SHOW, 0, 0);
            } else {
                msg(
                    null_mut(),
                    "GlideBind",
                    "Exit the previous GlideBind tray before starting this version.",
                    false,
                );
            }
            return;
        }
        let instance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(proc),
            hIcon: LoadIconW(instance, 1usize as _),
            ..zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("GlideBind"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return;
        }
        let restart = RegisterWindowMessageW(w!("TaskbarCreated"));
        let mut app = App::new(h);
        if tray_only {
            app.start(Job::Battery)
        } else {
            app.open()
        }
        let mut m = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if m.hwnd == h {
                app.event(m, restart)
            } else {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        DestroyWindow(h);
        CloseHandle(mutex);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sent_tray_clicks_reach_the_queue_once() {
        unsafe {
            let class = w!("GlideBindCallbackTest");
            let instance = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class,
                lpfnWndProc: Some(proc),
                ..zeroed()
            };
            assert_ne!(RegisterClassW(&wc), 0);
            let h = CreateWindowExW(
                0,
                class,
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                instance,
                null(),
            );
            assert!(!h.is_null());
            let mut m = zeroed();
            for button in [WM_LBUTTONUP, WM_RBUTTONUP] {
                SendMessageW(h, CALLBACK, 1, button as isize);
                assert_ne!(
                    PeekMessageW(&mut m, h, TRAY_EVENT, TRAY_EVENT, PM_REMOVE),
                    0
                );
                assert_eq!((m.wParam, m.lParam), (1, button as isize));
                assert_eq!(
                    PeekMessageW(&mut m, h, TRAY_EVENT, TRAY_EVENT, PM_REMOVE),
                    0
                );
            }
            SendMessageW(h, RegisterWindowMessageW(w!("TaskbarCreated")), 0, 0);
            assert_ne!(
                PeekMessageW(&mut m, h, RESTORE_ICON, RESTORE_ICON, PM_REMOVE),
                0
            );
            DestroyWindow(h);
            UnregisterClassW(class, instance);
        }
    }
    // Drive the production click path with an isolated queue and no HID worker.
    fn panel(page: u8) -> (App, Receiver<Job>) {
        let (tx, jobs) = channel();
        let mut app = unsafe { App::with_channels(null_mut(), tx, channel().1) };
        app.scale = 1.5;
        app.view.state = Some(device::sample().panel());
        app.view.page = page;
        app.layout = Layout::new(&app.view, 0, false, 0);
        (app, jobs)
    }

    fn pointer(app: &mut App, message: u32, x: f32, y: f32) {
        let px = |v: f32| (v * app.scale).round() as isize;
        let m = MSG {
            message,
            lParam: px(x) | (px(y - app.scroll) << 16),
            ..unsafe { zeroed() }
        };
        unsafe { app.event(m, 0) }
    }

    #[test]
    fn one_click_sends_one_revision_checked_edit() {
        for page in 0..=3 {
            let (sample, _) = panel(page);
            let revision = sample.view.state.unwrap().revision;
            let mut tested = 0;
            for item in &sample.layout.items {
                let Action::Change(edit) = &item.action else {
                    continue;
                };
                if item.kind == 6 {
                    continue;
                }
                let (mut app, jobs) = panel(page);
                let x = item.x + item.w / 2.;
                let y = item.y + item.h / 2.;
                pointer(&mut app, WM_LBUTTONDOWN, x, y);
                assert!(jobs.try_recv().is_err());
                pointer(&mut app, WM_LBUTTONUP, x, y);
                assert!(
                    matches!(jobs.try_recv(), Ok(Job::Edit(r, e)) if r == revision && e == *edit)
                );
                assert!(app.writing);
                pointer(&mut app, WM_LBUTTONDOWN, x, y);
                pointer(&mut app, WM_LBUTTONUP, x, y);
                assert!(jobs.try_recv().is_err() && app.queued.is_none());
                tested += 1;
            }
            assert!(tested > 0);
        }
    }

    #[test]
    fn dpi_track_requires_press_and_release_on_track() {
        let (mut app, jobs) = panel(3);
        let it = app.layout.items.iter().find(|it| it.kind == 6).unwrap();
        let y = it.y + 18.;
        let label = it.x + 165.;
        let track = it.x + 10.;
        for (start, end) in [(label, track), (track, label), (label, label)] {
            pointer(&mut app, WM_LBUTTONDOWN, start, y);
            pointer(&mut app, WM_LBUTTONUP, end, y);
            assert!(jobs.try_recv().is_err());
        }
        pointer(&mut app, WM_LBUTTONDOWN, track, y);
        pointer(&mut app, WM_LBUTTONUP, track, y);
        assert!(matches!(
            jobs.try_recv(),
            Ok(Job::Edit(_, Edit::LevelDpi(0, 200)))
        ));
    }

    #[test]
    fn privacy() {
        assert_eq!(
            device_id("HID#VID_DEAD&PID_BEEF&MI_01#not-for-reports"),
            Some("DEAD:BEEF".into())
        );
        assert_eq!(device_id("VID_ABQX&PID_4567"), None);
        assert_eq!(device_id("VID_046D&PID_C08B9"), None);
    }
    #[test]
    fn warning_hysteresis() {
        let mut w = false;
        let mut flags = vec![];
        for v in [87, 16, 15, 14, 10, 18, 15, 21, 15] {
            flags.push(alert(&mut w, Some(v)));
        }
        assert_eq!(
            flags,
            [false, false, true, false, false, false, false, false, true]
        );
    }
    #[test]
    fn accent() {
        use paint::{ink, swap};
        assert_eq!(swap(0xff00b9ff), 0xffb900);
        assert_eq!(ink(0xffb900), 0xff000000);
        assert_eq!(ink(0), 0xffffffff);
    }
    #[test]
    fn screens() {
        use crate::layout::{Action, Layout, View};
        let mut v = View {
            side: 3,
            ..View::default()
        };
        assert!(!Layout::new(&v, 0, false, 0)
            .items
            .iter()
            .any(|i| matches!(i.action, Action::Change(_))));
        v.state = Some(crate::device::sample().panel());
        for page in 0..4 {
            v.page = page;
            let ui = Layout::new(&v, 0, false, 0);
            for action in [
                Action::Refresh,
                Action::Page(u8::from(page == 0)),
                Action::Hide,
            ] {
                let mut hits = ui.items.iter().filter(|it| it.action == action);
                let icon = hits.next().unwrap();
                assert!(icon.active() && icon.y + icon.h <= 50.);
                assert!(hits.next().is_none());
            }
            for i in &ui.items {
                assert!(i.x >= 0. && i.x + i.w <= 386. && i.y + i.h <= ui.h);
            }
            assert!(ui
                .items
                .iter()
                .any(|i| matches!(i.action, Action::Change(_))));
        }
        v.state.as_mut().unwrap().writable = false;
        for page in 0..4 {
            v.page = page;
            assert!(!Layout::new(&v, 0, false, 0)
                .items
                .iter()
                .any(|i| matches!(i.action, Action::Change(_) | Action::Restore)));
        }
    }
}
