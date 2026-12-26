// SPDX-License-Identifier: AGPL-3.0-only
//! Drivers own all vendor traffic. Discovery never grants write access.
pub mod mchose;
use crate::platform;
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
use std::collections::BTreeSet;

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

fn classify(mut ids: BTreeSet<String>, verified: Option<&State>) -> Vec<(String, String)> {
    let mut rows = vec![];
    for driver in REGISTRY {
        let seen = ids.remove(driver.receiver());
        if let Some(state) =
            verified.filter(|s| driver.model() == s.model && driver.receiver() == s.receiver)
        {
            rows.push((
                driver.model().into(),
                if state.supported() {
                    "Supported"
                } else {
                    "Read only"
                }
                .into(),
            ));
        } else if seen {
            rows.push((
                format!("Receiver {}", driver.receiver()),
                "Unverified".into(),
            ));
        }
    }
    rows.extend(ids.into_iter().map(|id| (id, "Unsupported".into())));
    rows
}
pub fn scan(verified: Option<&State>) -> Vec<(String, String)> {
    match platform::mouse_ids() {
        Some(ids) => classify(ids, verified),
        None => vec![("Windows device list".into(), "Scan failed".into())],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy() {
        let ids = BTreeSet::from(["3837:100B".into(), "FFFF:0022".into()]);
        let mut s = mchose::sample().panel();
        assert_eq!(classify(ids.clone(), None)[0].1, "Unverified");
        assert_eq!(classify(ids.clone(), Some(&s))[0].1, "Supported");
        s.writable = false;
        let rows = classify(ids, Some(&s));
        assert_eq!(rows[0].1, "Read only");
        assert_eq!(rows[1].1, "Unsupported");
    }
    #[test]
    fn reject_ambiguous_or_unrelated_interfaces() {
        let path = "#vid_3837&pid_100b&mi_02&col02#".to_string();
        assert!(choose(REGISTRY, &[path.replace("col02", "col01")]).is_err());
        assert!(choose(REGISTRY, &[path.clone(), path.clone()]).is_err());
        assert!(choose(REGISTRY, &[path]).is_ok());
    }
}
