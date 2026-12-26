// SPDX-License-Identifier: AGPL-3.0-only
use crate::{
    device,
    paint::{ink, swap, Style},
    wide,
};
use std::{
    collections::BTreeMap,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{Registry::*, Threading::*},
        UI::{
            Accessibility::HIGHCONTRASTW, Controls::Dialogs::*, Input::*, Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
const PREF: &str = r"Software\GlideBind";
const RULES: &str = r"Software\GlideBind\Profiles";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
fn reg(key: &str, name: &str, default: u32) -> u32 {
    unsafe {
        let mut n = 4;
        let mut v = 0u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut v as *mut u32).cast(),
            &mut n,
        ) == 0
        {
            v
        } else {
            default
        }
    }
}
fn set(key: &str, name: &str, value: Option<u32>) -> bool {
    unsafe {
        let key = wide(key);
        let name = wide(name);
        if let Some(v) = value {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_DWORD,
                (&v as *const u32).cast(),
                4,
            ) == 0
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) == 0
        }
    }
}
pub fn tray_source() -> u32 {
    reg(PREF, "TraySource", 0)
}
pub fn pref(key: &str, value: u32) -> bool {
    set(PREF, key, Some(value))
}
const PERSONAL: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
pub fn style() -> Style {
    let theme = reg(PREF, "Theme", 0);
    let c = reg(PREF, "Accent", u32::MAX);
    let custom = c <= 0xffffff;
    let accent = if custom {
        c
    } else {
        reg(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent",
            "AccentColorMenu",
            0xd77800,
        )
    };
    Style {
        theme,
        custom,
        accent: 0xff000000 | swap(accent),
        light: match theme {
            1 => true,
            2 => false,
            _ => reg(PERSONAL, "AppsUseLightTheme", 1) != 0,
        },
        glass: false,
    }
}
#[repr(C)]
struct Policy {
    state: u32,
    flags: u32,
    tint: u32,
    animation: u32,
}
#[repr(C)]
struct Attr {
    id: u32,
    data: *mut Policy,
    size: usize,
}
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
pub unsafe fn glass(win: HWND, s: &mut Style) {
    let mut hc: HIGHCONTRASTW = zeroed();
    hc.cbSize = size_of::<HIGHCONTRASTW>() as u32;
    SystemParametersInfoW(
        SPI_GETHIGHCONTRAST,
        hc.cbSize,
        (&mut hc as *mut HIGHCONTRASTW).cast(),
        0,
    );
    let enabled = reg(PERSONAL, "EnableTransparency", 1) != 0 && hc.dwFlags & 1 == 0;
    for (a, v) in [(33u32, 2i32), (34, -2)] {
        DwmSetWindowAttribute(win, a, (&v as *const i32).cast(), 4);
    }
    set_glass(win, s, enabled);
}
pub unsafe fn set_glass(win: HWND, s: &mut Style, enabled: bool) {
    let mut policy = Policy {
        state: if enabled { 4 } else { 0 },
        flags: 0,
        tint: if s.light { 0xe5f5f5f5 } else { 0xd8202020 },
        animation: 0,
    };
    let mut attr = Attr {
        id: 19,
        data: &mut policy,
        size: size_of::<Policy>(),
    };
    s.glass = false;
    if let Some(f) = GetProcAddress(
        GetModuleHandleW(w!("user32.dll")),
        c"SetWindowCompositionAttribute".as_ptr().cast(),
    ) {
        let set: unsafe extern "system" fn(HWND, *mut Attr) -> i32 = std::mem::transmute(f);
        s.glass = set(win, &mut attr) != 0 && enabled;
    }
}
pub fn rule(path: &str, n: Option<u32>) -> bool {
    set(RULES, path, n)
}
pub fn rules() -> BTreeMap<String, u8> {
    unsafe {
        let mut map = BTreeMap::new();
        let mut key = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(RULES).as_ptr(),
            0,
            KEY_READ,
            &mut key,
        ) == 0
        {
            for i in 0..4096 {
                let mut path = [0u16; 1024];
                let (mut len, mut n, mut v, mut t) = (1024, 4, 0u32, 0);
                let err = RegEnumValueW(
                    key,
                    i,
                    path.as_mut_ptr(),
                    &mut len,
                    null(),
                    &mut t,
                    (&mut v as *mut u32).cast(),
                    &mut n,
                );
                if err == ERROR_NO_MORE_ITEMS {
                    break;
                }
                if err == 0 && t == REG_DWORD && (1..=3).contains(&v) {
                    map.insert(
                        String::from_utf16_lossy(&path[..len as usize]).to_lowercase(),
                        v as u8 - 1,
                    );
                }
            }
            RegCloseKey(key);
        }
        map
    }
}
fn command() -> String {
    format!(
        "\"{}\" --tray",
        std::env::current_exe().unwrap_or_default().display()
    )
}
fn startup() -> bool {
    unsafe {
        let mut v = [0u16; 2048];
        let mut n = 4096;
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN).as_ptr(),
            w!("GlideBind"),
            RRF_RT_REG_SZ,
            null_mut(),
            v.as_mut_ptr().cast(),
            &mut n,
        ) == 0
            && v.starts_with(&wide(&command()))
    }
}
pub fn toggle_start() -> bool {
    unsafe {
        if startup() {
            return set(RUN, "GlideBind", None);
        }
        let cmd = wide(&command());
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(RUN).as_ptr(),
            w!("GlideBind"),
            REG_SZ,
            cmd.as_ptr().cast(),
            2 * cmd.len() as u32,
        ) == 0
    }
}
pub unsafe fn foreground() -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    if pid == GetCurrentProcessId() {
        return None;
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return None;
    }
    let mut path = [0u16; 1024];
    let mut len = 1024;
    let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
    CloseHandle(process);
    (ok != 0).then(|| String::from_utf16_lossy(&path[..len as usize]).to_lowercase())
}
pub unsafe fn menu(win: HWND, map: &BTreeMap<String, u8>) -> i32 {
    let m = CreatePopupMenu();
    let sub = CreatePopupMenu();
    AppendMenuW(m, 0, 1, w!("Open GlideBind"));
    for i in 1..=3 {
        AppendMenuW(
            sub,
            0,
            i + 10,
            wide(&format!("Choose app for profile {i}...")).as_ptr(),
        );
    }
    for (i, (path, n)) in map.iter().enumerate() {
        let name = path.rsplit('\\').next().unwrap_or("").replace('&', "&&");
        AppendMenuW(
            sub,
            0,
            100 + i,
            wide(&format!("Remove  {name}  /  {}", n + 1)).as_ptr(),
        );
    }
    AppendMenuW(m, MF_POPUP, sub as usize, w!("Automatic profiles"));
    AppendMenuW(
        m,
        if startup() { MF_CHECKED } else { 0 },
        2,
        w!("Start with Windows"),
    );
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, 0, 4, w!("About GlideBind"));
    AppendMenuW(m, 0, 3, w!("Exit"));
    let mut p = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(win);
    let c = TrackPopupMenu(m, TPM_RIGHTBUTTON | TPM_RETURNCMD, p.x, p.y, 0, win, null());
    DestroyMenu(m);
    c
}
pub enum FileKind {
    Backup,
    App,
    Report,
}
pub unsafe fn pick(win: HWND, k: FileKind) -> Option<PathBuf> {
    let mut path = [0u16; 2048];
    let folder = device::folder().ok()?;
    let (filter, title) = match k {
        FileKind::Backup => ("GlideBind backups\0*.gbak\0", "Open"),
        FileKind::App => ("Applications\0*.exe\0", "Choose application"),
        FileKind::Report => ("Text file\0*.txt\0", "Save diagnostics"),
    };
    let filter = wide(filter);
    let title = wide(title);
    let dir = wide(&folder.to_string_lossy());
    let save = matches!(k, FileKind::Report);
    if save {
        copy(&mut path, "GlideBind-diagnostics.txt");
    }
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: win,
        lpstrTitle: title.as_ptr(),
        lpstrFilter: filter.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrInitialDir: if matches!(k, FileKind::Backup) {
            dir.as_ptr()
        } else {
            null()
        },
        Flags: OFN_NOCHANGEDIR
            | OFN_EXPLORER
            | OFN_PATHMUSTEXIST
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..zeroed()
    };
    let ok = if save {
        GetSaveFileNameW(&mut dialog)
    } else {
        GetOpenFileNameW(&mut dialog)
    };
    (ok != 0).then(|| {
        PathBuf::from(String::from_utf16_lossy(
            &path[..path.iter().position(|v| *v == 0).unwrap_or(0)],
        ))
    })
}
pub unsafe fn msg(h: HWND, title: &str, body: &str, ask: bool) -> bool {
    MessageBoxW(
        h,
        wide(body).as_ptr(),
        wide(title).as_ptr(),
        if ask { MB_YESNO | MB_DEFBUTTON2 } else { MB_OK },
    ) == IDYES
}
pub fn device_id(path: &str) -> Option<String> {
    let p = path.to_ascii_uppercase();
    let (_, tail) = p.split_once("VID_")?;
    let (v, p) = tail.split_once("&PID_")?;
    let product = p.get(..4)?;
    if !matches!(p.as_bytes().get(4), None | Some(b'&' | b'#' | 0)) {
        return None;
    }
    (v.len() == 4
        && v.bytes()
            .chain(product.bytes())
            .all(|x| x.is_ascii_hexdigit()))
    .then(|| format!("{v}:{product}"))
}
pub unsafe fn report(state: Option<crate::drivers::State>) -> String {
    let mut text = format!("GlideBind {} | Windows x64\r\n", env!("CARGO_PKG_VERSION"));
    if let Some(s) = state {
        let i = s.firmware;
        text+=&format!("{} | 2.4 GHz\r\nReceiver {}\r\nFirmware {}.{}.{}.{}\r\nWrite policy: {}\r\nDPI stage count: {}\r\nWireless polling index: {}\r\n",s.model,s.receiver,i[0],i[1],i[2],i[3],if s.supported(){"supported"}else{"read-only"},s.count,s.rate);
    } else {
        text += "No verified A7 V2 Ultra+ connection.\r\n";
    }
    let ids = mouse_ids().unwrap_or_default();
    text += "\r\nMouse interfaces (VID:PID only): ";
    text += &ids.into_keys().collect::<Vec<_>>().join(", ");
    text
}
fn copy(dst: &mut [u16], s: &str) {
    for (a, b) in dst.iter_mut().zip(s.encode_utf16()) {
        *a = b;
    }
}
pub fn alert(warned: &mut bool, n: Option<u8>) -> bool {
    if n.is_some_and(|i| i > 20) {
        *warned = false
    }
    if n.is_some_and(|i| i <= 15) && !*warned {
        *warned = true;
        true
    } else {
        false
    }
}
pub unsafe fn tray(h: HWND, n: Option<u8>, accent: u32, add: bool, low: bool) {
    let mut ni = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uCallbackMessage: WM_APP + 1,
        uFlags: NIF_TIP | NIF_MESSAGE | NIF_ICON,
        ..zeroed()
    };
    let dc = CreateCompatibleDC(null_mut());
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: 40,
            biWidth: 64,
            biHeight: -64,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        },
        ..zeroed()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bits.is_null() {
        DeleteDC(dc);
        return;
    }
    let old = SelectObject(dc, bmp);
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 64,
        bottom: 64,
    };
    let b = CreateSolidBrush(swap(accent));
    FillRect(dc, &r, b);
    DeleteObject(b);
    let font = CreateFontW(
        if n == Some(100) { -34 } else { -46 },
        0,
        0,
        0,
        700,
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        w!("Segoe UI"),
    );
    let prev = SelectObject(dc, font);
    SetTextColor(dc, swap(ink(accent)));
    SetBkMode(dc, 1);
    let label = wide(&n.map_or_else(|| "M".into(), |i| i.to_string()));
    DrawTextW(
        dc,
        label.as_ptr(),
        -1,
        &mut r,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    GdiFlush();
    for (i, p) in std::slice::from_raw_parts_mut(bits.cast::<u32>(), 4096)
        .iter_mut()
        .enumerate()
    {
        let x = ((i as i32 % 64 * 2 - 63).abs() - 40).max(0);
        let y = ((i as i32 / 64 * 2 - 63).abs() - 40).max(0);
        *p = if x * x + y * y > 576 {
            0
        } else {
            *p | 0xff000000
        };
    }
    SelectObject(dc, prev);
    DeleteObject(font);
    SelectObject(dc, old);
    DeleteDC(dc);
    let mask = CreateBitmap(64, 64, 1, 1, null());
    ni.hIcon = CreateIconIndirect(&ICONINFO {
        fIcon: 1,
        hbmMask: mask,
        hbmColor: bmp,
        ..zeroed()
    });
    DeleteObject(mask);
    DeleteObject(bmp);
    copy(
        &mut ni.szTip,
        &format!(
            "GlideBind  |  {}  |  {}",
            {
                let key = tray_source();
                if key == 0 {
                    "A7 V2 Ultra+".to_owned()
                } else {
                    crate::drivers::catalog::passive(
                        &format!("{:04X}:{:04X}", key >> 16, key & 65535),
                        Default::default(),
                    )
                    .name
                }
            },
            n.map_or_else(|| "Receiver unavailable".into(), |v| format!("{v}%"))
        ),
    );
    if low {
        ni.uFlags |= NIF_INFO;
        copy(&mut ni.szInfoTitle, "GlideBind battery");
        copy(
            &mut ni.szInfo,
            "Battery is at 15% or less. Connect the charging cable.",
        );
    }
    Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &ni);
    DestroyIcon(ni.hIcon);
}
pub unsafe fn remove(h: HWND) {
    Shell_NotifyIconW(
        NIM_DELETE,
        &NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            ..zeroed()
        },
    );
}

pub fn mouse_ids() -> Option<crate::drivers::catalog::Inventory> {
    unsafe {
        let mut n = 0;
        let size = size_of::<RAWINPUTDEVICELIST>() as u32;
        if GetRawInputDeviceList(null_mut(), &mut n, size) == u32::MAX || n >= 4096 {
            return None;
        }
        let mut ids = crate::drivers::catalog::Inventory::new();
        if n > 0 && n < 4096 {
            let mut list = vec![zeroed::<RAWINPUTDEVICELIST>(); n as usize];
            let count = GetRawInputDeviceList(list.as_mut_ptr(), &mut n, size);
            if count == u32::MAX {
                return None;
            }
            for d in list.iter().take(count as usize).filter(|d| d.dwType == 0) {
                let mut buf = [0u16; 1024];
                let mut len = 1024;
                if GetRawInputDeviceInfoW(
                    d.hDevice,
                    RIDI_DEVICENAME,
                    buf.as_mut_ptr().cast(),
                    &mut len,
                ) != u32::MAX
                {
                    if let Some(id) = device_id(&String::from_utf16_lossy(&buf)) {
                        let entry = ids.entry(id).or_default();
                        let mut bytes = size_of::<RID_DEVICE_INFO>() as u32;
                        let mut info: RID_DEVICE_INFO = zeroed();
                        info.cbSize = bytes;
                        if GetRawInputDeviceInfoW(
                            d.hDevice,
                            RIDI_DEVICEINFO,
                            (&mut info as *mut RID_DEVICE_INFO).cast(),
                            &mut bytes,
                        ) == size_of::<RID_DEVICE_INFO>() as u32
                            && info.dwType == RIM_TYPEMOUSE
                        {
                            let mouse = info.Anonymous.mouse;
                            entry.buttons = entry.buttons.max(mouse.dwNumberOfButtons);
                            entry.horizontal |= mouse.fHasHorizontalWheel != 0;
                        }
                    }
                }
            }
        }

        Some(ids)
    }
}
