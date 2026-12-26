// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only snapshots for Devices and the selected tray source.
mod fps;
mod logitech;
mod razer;
mod readers;
use super::{catalog, interfaces, platform};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Devices::HumanInterfaceDevice::*,
    Foundation::*,
    Storage::FileSystem::*,
    System::{Threading::*, IO::*},
};

#[derive(Default)]
struct Readings {
    model: Option<&'static str>,
    battery: Option<String>,
    sensitivity: Option<String>,
    hz: Option<u16>,
}
impl Readings {
    fn dpi(&mut self, x: u16, y: u16) {
        if x >= 50 && (y == 0 || y >= 50) {
            self.sensitivity = Some(if y == 0 || x == y {
                format!("{x} DPI")
            } else {
                format!("{x}/{y} DPI")
            })
        }
    }
    fn parts(self) -> Vec<String> {
        [
            self.battery,
            self.sensitivity,
            self.hz.map(|n| format!("{n} Hz")),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
pub(super) fn receiver(id: &str) -> bool {
    matches!(
        id,
        "046D:C539"
            | "046D:C53A"
            | "046D:C53D"
            | "046D:C53F"
            | "046D:C541"
            | "046D:C545"
            | "046D:C547"
            | "046D:C54D"
    )
}
fn eligible(id: &str) -> bool {
    readers::device(id).is_some()
        || fps::protocol(id).is_some()
        || receiver(id)
        || catalog::RAZER
            .iter()
            .chain(catalog::LOGITECH)
            .any(|(k, _)| *k == id)
}
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
unsafe fn open(path: &str, id: &str, access: u32, reply: bool) -> Option<(Handle, HIDP_CAPS)> {
    let logi = !id.starts_with("1532:");
    let h = CreateFileW(
        crate::wide(path).as_ptr(),
        access,
        3,
        null(),
        OPEN_EXISTING,
        if logi { FILE_FLAG_OVERLAPPED } else { 0 },
        null_mut(),
    );
    if h == INVALID_HANDLE_VALUE {
        return None;
    }
    let file = Handle(h);
    let mut a: HIDD_ATTRIBUTES = zeroed();
    a.Size = size_of::<HIDD_ATTRIBUTES>() as _;
    if HidD_GetAttributes(h, &mut a) == 0 || format!("{:04X}:{:04X}", a.VendorID, a.ProductID) != id
    {
        return None;
    }
    let mut data = zeroed();
    if HidD_GetPreparsedData(h, &mut data) == 0 {
        return None;
    }
    let mut caps: HIDP_CAPS = zeroed();
    let status = HidP_GetCaps(data, &mut caps);
    HidD_FreePreparsedData(data);
    if status != HIDP_STATUS_SUCCESS {
        return None;
    }
    if let Some(kind) = readers::device(id) {
        return kind.accepts(&caps, reply).then_some((file, caps));
    }
    if let Some(proto) = fps::protocol(id) {
        return proto.accepts(path, &caps).then_some((file, caps));
    }
    if caps.UsagePage < 0xff00 {
        return None;
    }
    (if logi {
        caps.UsagePage == 0xff00
            && caps.InputReportByteLength == 20
            && caps.OutputReportByteLength == 20
    } else {
        caps.FeatureReportByteLength == 91
    })
    .then_some((file, caps))
}
unsafe fn transfer(h: HANDLE, p: &mut [u8], write: bool, timeout: u32) -> Option<()> {
    let ev = CreateEventW(null(), 1, 0, null());
    if ev.is_null() {
        return None;
    }
    let _guard = Handle(ev);
    let mut op: OVERLAPPED = zeroed();
    op.hEvent = ev;
    let mut n = 0;
    let done = if write {
        WriteFile(h, p.as_ptr(), p.len() as u32, &mut n, &mut op)
    } else {
        ReadFile(h, p.as_mut_ptr(), p.len() as u32, &mut n, &mut op)
    };
    if done == 0 {
        if GetLastError() != ERROR_IO_PENDING {
            return None;
        }
        if WaitForSingleObject(ev, timeout) != WAIT_OBJECT_0 {
            // Drain cancellation before the OS loses access to the stack buffers.
            CancelIoEx(h, &op);
            GetOverlappedResult(h, &op, &mut n, 1);
            return None;
        }
        if GetOverlappedResult(h, &op, &mut n, 0) == 0 {
            return None;
        }
    }
    (n as usize == p.len()).then_some(())
}
fn query(paths: &[String], id: &str, battery_only: bool) -> Option<Readings> {
    if !eligible(id) {
        return None;
    }
    if let Some(kind) = readers::device(id) {
        return readers::query(paths, id, kind, battery_only);
    }
    let mut candidates = paths.iter().filter(|p| {
        platform::device_id(p).as_deref() == Some(id) && unsafe { open(p, id, 0, false) }.is_some()
    });
    let path = candidates.next()?;
    if candidates.next().is_some() {
        return None;
    }
    unsafe {
        let proto = fps::protocol(id);
        let access = if proto == Some(fps::Protocol::Beken) {
            GENERIC_READ
        } else {
            GENERIC_READ | GENERIC_WRITE
        };
        let (handle, caps) = open(path, id, access, false)?;
        if let Some(proto) = proto {
            return proto.read(handle.0, &caps);
        }
        let h = handle.0;
        let data = if id.starts_with("046D:") {
            let mut ready = true;
            logitech::read(receiver(id), |mut p| {
                if !ready {
                    return None;
                }
                ready = false;
                transfer(h, &mut p, true, 180)?;
                for _ in 0..12 {
                    let mut r = [0; 20];
                    transfer(h, &mut r, false, 180)?;
                    if r[..4] == p[..4] {
                        ready = true;
                        return Some(r);
                    }
                    if r[..3] == [17, p[1], 255] && r[3..5] == p[2..4] {
                        ready = true;
                        return None;
                    }
                }
                None
            })
        } else {
            razer::read(id, |p| {
                if HidD_SetFeature(h, p.as_ptr().cast(), 91) == 0 {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
                let mut r = [0; 91];
                (HidD_GetFeature(h, r.as_mut_ptr().cast(), 91) != 0).then_some(r)
            })
        };
        Some(data)
    }
}
static BUSY: AtomicBool = AtomicBool::new(false);
pub(super) fn populate(ids: &catalog::Inventory, rows: &mut [catalog::Row]) {
    collect(ids, rows, false)
}
fn collect(ids: &catalog::Inventory, rows: &mut [catalog::Row], battery_only: bool) {
    let mut targets: Vec<_> = ids.keys().filter(|id| eligible(id)).cloned().collect();
    targets.sort_by_key(|id| fps::protocol(id) == Some(fps::Protocol::Beken));
    if targets.is_empty() {
        return;
    }
    for row in rows.iter_mut() {
        if targets.iter().any(|id| row.detail.starts_with(id)) && !row.detail.contains('\n') {
            row.detail.push_str("\nReadings unavailable")
        }
    }
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let (tx, rx) = mpsc::channel();
    if thread::Builder::new()
        .spawn(move || {
            if let Ok(paths) = interfaces() {
                for id in targets {
                    let value = query(&paths, &id, battery_only);
                    if tx.send((id, value)).is_err() {
                        break;
                    }
                }
            }
            BUSY.store(false, Ordering::Release);
        })
        .is_err()
    {
        BUSY.store(false, Ordering::Release);
        return;
    }
    let start = std::time::Instant::now();
    while let Ok((id, value)) =
        rx.recv_timeout(Duration::from_secs(7).saturating_sub(start.elapsed()))
    {
        if let Some(value) = value {
            let model = value.model;
            let percent = value
                .battery
                .as_deref()
                .and_then(|s| s.trim_start_matches('~').strip_suffix('%'))
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|v| *v <= 100);
            let parts = value.parts();
            if parts.is_empty() {
                continue;
            }
            let value = parts.join("   \u{b7}   ");
            for row in rows.iter_mut().filter(|r| r.detail.starts_with(&id)) {
                if let Some(name) = model {
                    row.name = name.to_owned()
                }
                row.percent = percent;
                row.source = source(&id);
                if let Some(pos) = row.detail.find('\n') {
                    row.detail.replace_range(pos + 1.., &value)
                }
            }
        }
    }
}
#[test]
fn exact_ids_only() {
    for id in ["046D:C539", "046D:C094", "1532:00C1"] {
        assert!(eligible(id));
        assert_eq!(catalog::passive(id, Default::default()).status, "Read only")
    }
    for id in ["046D:C52B", "1532:FFFF", "3837:100B", "046D:C0941"] {
        assert!(!eligible(id))
    }
}

#[test]
fn fps_getters_are_separately_allowlisted() {
    for id in [
        "1038:FFFF",
        "3554:FFFF",
        "1D57:FA61",
        "373B:FFFF",
        "361D:FFFF",
        "3367:FFFF",
    ] {
        assert!(!eligible(id))
    }
    for id in ["1038:1838", "3554:F505", "1D57:FA60", "373B:1216"] {
        assert!(eligible(id))
    }
}
fn source(id: &str) -> u32 {
    u32::from_str_radix(&id.replace(':', ""), 16).unwrap_or(0)
}
pub(super) fn selected(key: u32) -> Option<u8> {
    let mut ids = platform::mouse_ids()?;
    ids.retain(|id, _| source(id) == key && eligible(id));
    let (id, caps) = ids.first_key_value()?;
    let mut rows = [catalog::passive(id, *caps)];
    collect(&ids, &mut rows, true);
    rows[0].percent
}

#[test]
fn sources_are_unique_and_reader_ids_are_bounded() {
    let mut keys = std::collections::BTreeSet::new();
    let mut count = 0;
    for (id, _) in catalog::FPS {
        let key = source(id);
        assert_ne!(key, 0);
        assert!(keys.insert(key));
        if eligible(id) {
            count += 1;
        }
    }
    assert_eq!(count, 69);
    assert_eq!(source("1038:1838"), 0x10381838);
}
