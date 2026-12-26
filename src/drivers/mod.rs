// SPDX-License-Identifier: AGPL-3.0-only
//! Drivers own all vendor traffic. Discovery never grants write access.
pub mod catalog;
pub mod mchose;
mod telemetry;
pub fn tray_reading(key: u32) -> Option<u8> {
    telemetry::selected(key)
}
use crate::platform;
use catalog::{Inventory, Row};
use std::path::PathBuf;
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Slot(u8),
    Stage(u8),
    Rate(u8),
    Toggle(u8),
    Sleep(u8),
    Debounce(u8),
    Dpi(u16),
    Levels(u8),
    LevelDpi(u8, u16),
    Mode(u8),
    Lift(u8),
    Button(u8, u8, u8),
}
#[derive(Clone)]
pub enum Job {
    Battery,
    Scan,
    Read,
    Edit(Revision, Edit),
    Save(Revision),
    Restore(Revision, PathBuf),
    Auto(u8),
}
impl Job {
    pub fn write(&self) -> bool {
        !matches!(self, Self::Battery | Self::Read | Self::Scan)
    }
}

pub type Result<T> = std::result::Result<T, &'static str>;
#[derive(Clone, Copy, PartialEq)]
pub enum Revision {
    A7(mchose::Data),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Binding {
    Default,
    Key(u8, u8),
    Macro,
    Custom,
}

/// Normalised panel data. Only the originating driver interprets revision bytes.
#[derive(Clone, Copy, PartialEq)]
pub struct State {
    pub model: &'static str,
    pub receiver: &'static str,
    pub revision: Revision,
    pub firmware: [u8; 4],
    pub battery: u8,
    pub charging: bool,
    pub writable: bool,
    pub slot: u8,
    pub stage: u8,
    pub count: u8,
    pub dpi: [u16; 6],
    pub rate: u8,
    pub mode: u8,
    pub lift: u8,
    pub sleep: u8,
    pub debounce: u8,
    pub filters: u8,
    pub bindings: [Binding; 2],
}
impl State {
    pub fn supported(&self) -> bool {
        self.writable
    }
}

pub trait Driver: Sync {
    fn receiver(&self) -> &'static str;
    fn model(&self) -> &'static str;

    fn accepts(&self, path: &str) -> bool;
    fn execute(&self, job: &Job, original: &mut Option<u8>) -> Result<State>;
}
static REGISTRY: &[&dyn Driver] = &[&mchose::A7];

fn interfaces() -> Result<Vec<String>> {
    use std::ptr::null;
    use windows_sys::Win32::Devices::{DeviceAndDriverInstallation::*, HumanInterfaceDevice::*};
    unsafe {
        let mut id = std::mem::zeroed();
        HidD_GetHidGuid(&mut id);
        let mut n = 0;
        if CM_Get_Device_Interface_List_SizeW(&mut n, &id, null(), 0) != 0 || n == 0 {
            return Err("Cannot list receivers");
        }
        let mut paths = vec![0; n as usize];
        if CM_Get_Device_Interface_ListW(&id, null(), paths.as_mut_ptr(), n, 0) != 0 {
            return Err("Cannot list receivers");
        }

        Ok(paths
            .split(|x| *x == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf16_lossy(p).to_ascii_lowercase())
            .collect())
    }
}
fn choose<'a>(drivers: &'a [&'a dyn Driver], paths: &[String]) -> Result<&'a dyn Driver> {
    let mut selected = None;
    for path in paths {
        for driver in drivers {
            if driver.accepts(path) && selected.replace(*driver).is_some() {
                return Err("Connect one receiver only");
            }
        }
    }
    selected.ok_or("Receiver unavailable")
}

pub fn execute(job: &Job, original: &mut Option<u8>) -> Result<State> {
    let paths = interfaces()?;
    choose(REGISTRY, &paths)?.execute(job, original)
}

fn classify(mut ids: Inventory, verified: Option<&State>, paired: Option<Row>) -> Vec<Row> {
    let mut rows = vec![];
    for driver in REGISTRY {
        let seen = ids.remove(driver.receiver()).is_some();
        if let Some(s) =
            verified.filter(|s| driver.model() == s.model && driver.receiver() == s.receiver)
        {
            let [a, b, c, d] = s.firmware;
            rows.push(Row::new(
                driver.model(),
                format!(
                    "{}   ·   FW {a}.{b}.{c}.{d}   ·   {}%",
                    s.receiver, s.battery
                ),
                if s.supported() {
                    "Supported"
                } else {
                    "Read only"
                },
            ));
        } else if seen && paired.is_none() {
            rows.push(Row::new("MCHOSE receiver", driver.receiver(), "Unverified"));
        }
    }
    if verified.is_none() {
        rows.extend(paired);
    }
    rows.extend(
        ids.into_iter()
            .map(|(id, caps)| catalog::passive(&id, caps)),
    );
    rows
}
pub fn scan(verified: Option<&State>) -> Vec<Row> {
    match platform::mouse_ids() {
        Some(ids) => {
            let paired = if verified.is_none() && ids.contains_key("3837:100B") {
                mchose::Mouse::paired_status()
            } else {
                None
            };
            let mut rows = classify(ids.clone(), verified, paired);
            telemetry::populate(&ids, &mut rows);
            rows
        }
        None => vec![Row::new("Windows device list", "Try again", "Scan failed")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_inventory_keeps_a_single_write_target() {
        let ids = [
            "3837:100B",
            "046D:C08B",
            "1532:00C0",
            "3837:4015",
            "1038:1838",
            "373B:1154",
            "3554:F58A",
            "1D57:FA60",
        ];
        let paths: Vec<_> = ids
            .iter()
            .map(|id| {
                format!("#vid_{}&pid_{}&mi_02&col02#", &id[..4], &id[5..]).to_ascii_lowercase()
            })
            .collect();
        assert_eq!(choose(REGISTRY, &paths).unwrap().receiver(), "3837:100B");
        assert!(choose(REGISTRY, &paths[1..]).is_err());
        let inventory: Inventory = ids
            .iter()
            .map(|id| (id.to_string(), Default::default()))
            .collect();
        let rows = classify(inventory.clone(), Some(&mchose::sample().panel()), None);
        assert_eq!(rows.iter().filter(|r| r.status == "Supported").count(), 1);
        assert_eq!(
            rows.iter().filter(|r| r.status == "Read only").count(),
            ids.len() - 1
        );
        let sibling = catalog::paired(&[55, 56, 24, 64, 1, 2, 3, 4, 0, 78, 0]).unwrap();
        let rows = classify(inventory, None, Some(sibling));
        assert_eq!(rows.len(), ids.len());
        assert!(rows.iter().all(|r| r.status == "Read only"));
    }
    #[test]
    fn policy() {
        let ids = Inventory::from([
            ("3837:100B".into(), Default::default()),
            ("FFFF:0022".into(), Default::default()),
        ]);
        let mut s = mchose::sample().panel();
        assert_eq!(classify(ids.clone(), None, None)[0].status, "Unverified");
        assert_eq!(classify(ids.clone(), Some(&s), None)[0].status, "Supported");
        s.writable = false;
        let rows = classify(ids, Some(&s), None);
        assert_eq!(rows[0].status, "Read only");
        assert_eq!(rows[1].status, "Unsupported");
    }
    #[test]
    fn reject_ambiguous_or_unrelated_interfaces() {
        let path = "#vid_3837&pid_100b&mi_02&col02#".to_string();
        assert!(choose(REGISTRY, &[path.replace("col02", "col01")]).is_err());
        assert!(choose(REGISTRY, &[path.clone(), path.clone()]).is_err());
        assert!(choose(REGISTRY, &[path]).is_ok());
    }
}
