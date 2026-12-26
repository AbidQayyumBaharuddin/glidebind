// SPDX-License-Identifier: AGPL-3.0-only
//! On-demand snapshots only. No settings, profile or tray dispatch.
mod logitech;
mod razer;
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
    receiver(id)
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
unsafe fn open(path: &str, id: &str, access: u32) -> Option<Handle> {
    let logi = id.starts_with("046D:");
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
    if status != HIDP_STATUS_SUCCESS || caps.UsagePage < 0xff00 {
        return None;
    }
    (if logi {
        caps.UsagePage == 0xff00
            && caps.InputReportByteLength == 20
            && caps.OutputReportByteLength == 20
    } else {
        caps.FeatureReportByteLength == 91
    })
    .then_some(file)
}
unsafe fn transfer(h: HANDLE, p: &mut [u8; 20], write: bool) -> Option<()> {
    let ev = CreateEventW(null(), 1, 0, null());
    if ev.is_null() {
        return None;
    }
    let _guard = Handle(ev);
    let mut op: OVERLAPPED = zeroed();
    op.hEvent = ev;
    let mut n = 0;
    let done = if write {
        WriteFile(h, p.as_ptr(), 20, &mut n, &mut op)
    } else {
        ReadFile(h, p.as_mut_ptr(), 20, &mut n, &mut op)
    };
    if done == 0 {
        if GetLastError() != ERROR_IO_PENDING {
            return None;
        }
        if WaitForSingleObject(ev, 180) != WAIT_OBJECT_0 {
            // Drain cancellation before the OS loses access to the stack buffers.
            CancelIoEx(h, &op);
            GetOverlappedResult(h, &op, &mut n, 1);
            return None;
        }
        if GetOverlappedResult(h, &op, &mut n, 0) == 0 {
            return None;
        }
    }
    (n == 20).then_some(())
}
fn query(paths: &[String], id: &str) -> Option<String> {
    let mut candidates = paths.iter().filter(|p| {
        platform::device_id(p).as_deref() == Some(id) && unsafe { open(p, id, 0) }.is_some()
    });
    let path = candidates.next()?;
    if candidates.next().is_some() {
        return None;
    }
    unsafe {
        let handle = open(path, id, GENERIC_READ | GENERIC_WRITE)?;
        let h = handle.0;
        let data = if id.starts_with("046D:") {
            let mut ready = true;
            logitech::read(receiver(id), |mut p| {
                if !ready {
                    return None;
                }
                ready = false;
                transfer(h, &mut p, true)?;
                for _ in 0..12 {
                    let mut r = [0; 20];
                    transfer(h, &mut r, false)?;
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
        let parts = data.parts();
        (!parts.is_empty()).then(|| parts.join("   \u{b7}   "))
    }
}
static BUSY: AtomicBool = AtomicBool::new(false);
pub(super) fn populate(ids: &catalog::Inventory, rows: &mut [catalog::Row]) {
    let targets: Vec<_> = ids.keys().filter(|id| eligible(id)).cloned().collect();
    if targets.is_empty() {
        return;
    }
    for row in rows.iter_mut() {
        if targets.iter().any(|id| row.detail.starts_with(id)) {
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
                    let value = query(&paths, &id);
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
        rx.recv_timeout(Duration::from_secs(3).saturating_sub(start.elapsed()))
    {
        if let Some(value) = value {
            for row in rows.iter_mut().filter(|r| r.detail.starts_with(&id)) {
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
fn fps_discovery_never_sends_vendor_queries() {
    for (id, _) in catalog::FPS {
        assert!(!eligible(id), "{id}");
    }
}
