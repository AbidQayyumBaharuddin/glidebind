// SPDX-License-Identifier: AGPL-3.0-only
//! 3837:100B receiver, 3837:4021 mouse. See the OpenMouse protocol notes in README.
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    thread::sleep,
    time::Duration,
};
use windows_sys::Win32::{
    Devices::HumanInterfaceDevice::*, Foundation::*, Security::Cryptography::*,
    Storage::FileSystem::*, System::Threading::*,
};
pub type Result<T> = std::result::Result<T, &'static str>;
pub type Data = [u8; 63];
pub const ID: [u8; 8] = [55, 56, 33, 64, 5, 46, 2, 4];
#[derive(Clone, Copy, PartialEq)]
pub struct State {
    pub info: Data,
    pub d: Data,
}
impl State {
    pub fn panel(&self) -> super::State {
        use super::{Binding, Driver};
        let d = &self.d;
        super::State {
            model: A7.model(),
            receiver: A7.receiver(),
            revision: super::Revision::A7(*d),
            firmware: self.info[4..8].try_into().unwrap(),
            battery: self.info[9],
            charging: self.info[10] == 1,
            writable: self.supported(),
            slot: d[0],
            stage: d[2] & 15,
            count: d[16],
            dpi: std::array::from_fn(|i| dpi(d, i as u8)),
            rate: d[2] >> 4,
            mode: d[17] >> 6,
            lift: d[17] & 3,
            sleep: d[19],
            debounce: d[18],
            filters: d[17] & 28,
            bindings: std::array::from_fn(|i| {
                let j = 32 + 4 * i;
                match d[j] & 15 {
                    0 => Binding::Default,
                    2 if d[j + 1] < 8 => Binding::Key(d[j + 1], d[j + 2]),
                    4 => Binding::Macro,
                    _ => Binding::Custom,
                }
            }),
        }
    }
    pub fn supported(&self) -> bool {
        self.info[..8] == ID
    }
}
use super::Edit;
pub fn dpi(d: &Data, i: u8) -> u16 {
    let j = 4 + i as usize * 2;
    u16::from_le_bytes([d[j], d[j + 1]])
}
fn valid(d: &Data) -> bool {
    d[0] < 3
        && (1..=6).contains(&d[16])
        && d[2] & 15 < d[16]
        && d[2] < 96
        && (0..d[16]).all(|i| (50..=42000).contains(&dpi(d, i)))
}
pub fn edit(mut d: Data, e: &Edit) -> Result<Data> {
    use Edit::*;
    if !valid(&d) {
        return Err("Invalid profile");
    }
    match *e {
        Slot(i @ 0..=2) => d[0] = i,
        Stage(i) if i < d[16] => {
            d[1] = d[1] & 240 | i;
            d[2] = d[2] & 240 | i;
            d[3] = i
        }
        Rate(i @ 0..=5) => d[2] = d[2] & 15 | i << 4,
        Toggle(i @ (4 | 8 | 16)) => d[17] ^= i,
        Sleep(v @ 0..=60) => d[19] = v,
        Debounce(v @ 0..=8) => d[18] = v,
        Mode(i @ (0 | 2 | 3)) => d[17] = d[17] & 63 | i << 6,
        Lift(i @ 0..=2) => d[17] = d[17] & 252 | i,
        Levels(count @ 1..=6) => {
            for i in d[16]..count {
                let j = 2 * i as usize;
                if !(200..=42000).contains(&dpi(&d, i)) || d[4 + j..6 + j] != d[51 + j..53 + j] {
                    return Err("Configure missing levels in M HUB first");
                }
            }
            d[16] = count;
            if d[1] & 15 >= count || d[2] & 15 >= count || d[3] >= count {
                let i = count - 1;
                d[1] = d[1] & 240 | i;
                d[2] = d[2] & 240 | i;
                d[3] = i;
            }
        }
        LevelDpi(i, v) if i < d[16] && (200..=42000).contains(&v) && v % 50 == 0 => {
            let n = i as usize * 2;
            if d[4 + n..6 + n] != d[51 + n..53 + n] {
                return Err("Separate axes unsupported");
            }
            for j in [4 + n, 51 + n] {
                d[j..j + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        Dpi(v) if (100..=42000).contains(&v) && v % 50 == 0 => {
            let n = (d[2] & 15) as usize * 2;
            if d[4 + n..6 + n] != d[51 + n..53 + n] {
                return Err("Separate axes unsupported");
            }
            for i in [4 + n, 51 + n] {
                d[i..i + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        Button(i @ (3 | 4), mods @ 0..=7, k @ (0 | 4..=29 | 58..=69)) if k != 0 || mods == 0 => {
            let n = 20 + 4 * i as usize;
            if d[n] & 15 == 4 {
                return Err("Macro protected");
            }
            d[n..n + 4].copy_from_slice(&[i << 4 | if k == 0 { 0 } else { 2 }, mods, k, 0]);
        }
        _ => return Err("Invalid setting"),
    }
    Ok(d)
}
use super::Job;
pub struct A7;
impl super::Driver for A7 {
    fn accepts(&self, path: &str) -> bool {
        path.contains("#vid_3837&pid_100b&mi_02&col02#")
    }
    fn receiver(&self) -> &'static str {
        "3837:100B"
    }
    fn model(&self) -> &'static str {
        "A7 V2 Ultra+"
    }
    fn execute(&self, job: &Job, original: &mut Option<u8>) -> Result<super::State> {
        use super::Revision::A7 as Token;
        let mut m = if matches!(job, Job::Edit(..) | Job::Restore(..)) {
            retry_read(|| Mouse::open(true))?
        } else {
            Mouse::open(!matches!(job, Job::Battery))?
        };
        match job {
            Job::Battery | Job::Read | Job::Scan => {}
            Job::Save(Token(d)) => {
                if *d != m.state.d {
                    return Err("Refresh first");
                }
                m.save(true)?;
            }
            Job::Edit(Token(d), e) => m.apply(*d, e)?,
            Job::Restore(Token(d), file) => m.restore(*d, file)?,
            Job::Auto(slot) => {
                *original = Some(m.state.d[0]);
                if *slot != m.state.d[0] {
                    m.apply(m.state.d, &Edit::Slot(*slot))?;
                }
            }
        }
        Ok(m.state.panel())
    }
}

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
struct Bus(Owned);
impl Drop for Bus {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0 .0);
        }
    }
}
pub struct Mouse {
    h: Owned,
    path: String,
    pub state: State,
    _bus: Bus,
}
const WAKE: &str = "Wake mouse and refresh";
// Only retry a timed-out read. Never replay a configuration command.
fn retry_read<T>(mut read: impl FnMut() -> Result<T>) -> Result<T> {
    match read() {
        Err(WAKE) => {
            sleep(Duration::from_millis(150));
            read()
        }
        result => result,
    }
}
impl Mouse {
    pub fn open(full: bool) -> Result<Self> {
        let mut m = Self::connect()?;
        m.state.info = m.read(6)?;
        if full {
            m.state.d = m.read(103)?;
        }
        Ok(m)
    }
    pub(super) fn paired_status() -> Option<super::catalog::Row> {
        let m = Self::connect().ok()?;
        let info = m.read_report(6, true).ok()?;
        super::catalog::paired(&info)
    }
    fn connect() -> Result<Self> {
        unsafe {
            let gate = CreateMutexW(null(), 0, windows_sys::core::w!("Local\\MHelperA7Bus"));
            if gate.is_null() {
                return Err("Cannot lock receiver");
            }
            let lock = Owned(gate);
            if !matches!(
                WaitForSingleObject(gate, 3000),
                WAIT_OBJECT_0 | WAIT_ABANDONED
            ) {
                return Err("Receiver busy");
            }
            let bus = Bus(lock);
            let mut candidates = super::interfaces()?
                .into_iter()
                .filter(|path| super::Driver::accepts(&A7, path));
            let path = candidates.next().ok_or("Receiver unavailable")?;
            if candidates.next().is_some() {
                return Err("Connect one receiver only");
            }
            let file = CreateFileW(
                crate::wide(&path).as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                3,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            );
            if file == INVALID_HANDLE_VALUE {
                return Err("Receiver busy");
            }
            let m = Self {
                h: Owned(file),
                path,
                state: State {
                    info: [0; 63],
                    d: [0; 63],
                },
                _bus: bus,
            };
            Ok(m)
        }
    }
    fn send(&self, cmd: u8, args: &[u8]) -> Result<()> {
        let mut b = [0u8; 65];
        b[0] = if matches!(cmd, 103 | 87 | 82) { 18 } else { 17 };
        b[1] = !cmd;
        for (out, x) in b[2..].iter_mut().zip(args) {
            *out = !*x
        }
        if unsafe { HidD_SetFeature(self.h.0, b.as_mut_ptr().cast(), 65) } == 0 {
            return Err("Receiver busy");
        }
        Ok(())
    }
    fn read(&self, cmd: u8) -> Result<Data> {
        self.read_report(cmd, false)
    }
    fn read_report(&self, cmd: u8, discovery: bool) -> Result<Data> {
        if discovery && cmd != 6 {
            return Err("Identity only");
        }
        let mut last: Option<Data> = None;
        let size = if cmd == 6 { 11 } else { 63 };
        for i in 0..24 {
            if i % 8 == 0 {
                self.send(cmd, &[])?;
            }
            sleep(Duration::from_millis(45));
            let mut b = [0u8; 65];
            b[0] = if cmd == 6 { 17 } else { 18 };
            if unsafe { HidD_GetFeature(self.h.0, b.as_mut_ptr().cast(), 65) } == 0 || b[1] != !cmd
            {
                continue;
            }
            let d: Data = std::array::from_fn(|i| !b[i + 2]);
            if if cmd == 6 {
                d[..2] != ID[..2] || d[9] > 100
            } else {
                !valid(&d)
            } {
                continue;
            }
            if last.is_some_and(|x| x[..size] == d[..size]) {
                if cmd == 6 && !discovery && d[..4] != ID[..4] {
                    return Err("Read only. Open Devices");
                }
                return Ok(d);
            }
            last = Some(d);
        }
        Err(WAKE)
    }
    pub fn save(&self, manual: bool) -> Result<PathBuf> {
        save(&folder()?, &self.path, &self.state, manual)
    }
    pub fn load(&self, file: &Path) -> Result<Data> {
        load(file, &self.path, &self.state)
    }
    pub fn apply(&mut self, before: Data, e: &Edit) -> Result<()> {
        let d = edit(before, e)?;
        self.commit(before, d, Some(e))
    }
    pub fn restore(&mut self, before: Data, file: &Path) -> Result<()> {
        let d = self.load(file)?;
        self.commit(before, d, None)
    }
    fn commit(&mut self, before: Data, d: Data, e: Option<&Edit>) -> Result<()> {
        if !self.state.supported() {
            return Err("Firmware is read-only");
        }
        if before != self.state.d || retry_read(|| self.read(103))? != before {
            return Err("State changed. Refresh first.");
        }
        if d == before {
            return Ok(());
        }
        self.save(false)?;
        if retry_read(|| self.read(6))?[..8] != ID || retry_read(|| self.read(103))? != before {
            return Err("State changed. Refresh first.");
        }
        match e {
            Some(Edit::Slot(i)) => self.send(88, &[*i])?,
            Some(Edit::Button(i, m, k)) => {
                self.send(82, &[*i, 0, if *k == 0 { 0 } else { 2 }, *m, *k, 0])?
            }
            Some(Edit::Sleep(v)) => self.send(10, &[u8::from(*v != 0), *v])?,
            _ => self.send(87, &d)?,
        }
        sleep(Duration::from_millis(
            if matches!(
                e,
                None | Some(Edit::Toggle(_) | Edit::Mode(_) | Edit::Lift(_))
            ) {
                2200
            } else {
                750
            },
        ));
        // Some receivers briefly return the previous profile after a write.
        // Recheck identity and read once more. Never repeat the write.
        let first = self.read(103);
        self.state.d = if first.is_err() || first == Ok(before) {
            sleep(Duration::from_millis(450));
            if self.read(6)?[..8] != ID {
                return Err("Device changed. Refresh first.");
            }
            self.read(103)?
        } else {
            first?
        };
        if self.state.d[0] != d[0] || (!matches!(e, Some(Edit::Slot(_))) && self.state.d != d) {
            return Err("Unconfirmed. Refresh before retrying.");
        }
        Ok(())
    }
}
const IO: &str = "Backup file error";
pub fn folder() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(IO)?)
        .join("GlideBind")
        .join("Backups"))
}
// Preserve the v1 DPAPI entropy byte-for-byte for existing backups.
fn protect(path: &str, info: &Data, input: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    let salt = format!(
        "GlideBind/1/{}/{}",
        path.to_ascii_lowercase(),
        info[..8]
            .iter()
            .map(|v| format!("{v:02X}"))
            .collect::<Vec<_>>()
            .join("-")
    );
    let blob = |b: &[u8]| CRYPT_INTEGER_BLOB {
        cbData: b.len() as u32,
        pbData: b.as_ptr().cast_mut(),
    };
    unsafe {
        let mut out = std::mem::zeroed();
        let res = if encrypt {
            CryptProtectData(
                &blob(input),
                null(),
                &blob(salt.as_bytes()),
                null(),
                null(),
                1,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &blob(input),
                null_mut(),
                &blob(salt.as_bytes()),
                null(),
                null(),
                1,
                &mut out,
            )
        };
        if res == 0 {
            return Err("Backup damaged or incompatible");
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}
fn load(file: &Path, path: &str, s: &State) -> Result<Data> {
    if fs::metadata(file).map_err(|_| IO)?.len() > 8192 {
        return Err(IO);
    }
    let b = fs::read(file).map_err(|_| IO)?;
    let d: Data = protect(path, &s.info, &b, false)?
        .try_into()
        .map_err(|_| IO)?;
    if !valid(&d) || d[0] != s.d[0] {
        return Err("Select the original profile first");
    }
    Ok(d)
}
fn save(dir: &Path, path: &str, s: &State, manual: bool) -> Result<PathBuf> {
    if !valid(&s.d) {
        return Err("Invalid profile");
    }
    fs::create_dir_all(dir).map_err(|_| IO)?;
    let prefix = format!("{}-P{}-", if manual { "Saved" } else { "Auto" }, s.d[0] + 1);
    if !manual {
        if let Some(p) = fs::read_dir(dir)
            .map_err(|_| IO)?
            .flatten()
            .map(|x| x.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|v| v.to_string_lossy().starts_with(&prefix))
                    && p.extension().is_some_and(|x| x == "gbak")
            })
            .max()
        {
            if load(&p, path, s) == Ok(s.d) {
                return Ok(p);
            }
        }
    }
    let t = unsafe {
        let mut t = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
        t
    };
    let f = dir.join(format!(
        "{prefix}{:04}{:02}{:02}-{:02}{:02}{:02}-{:03}0000.gbak",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    ));
    let b = protect(path, &s.info, &s.d, true)?;
    let mut stream = fs::File::create_new(&f).map_err(|_| IO)?;
    stream
        .write_all(&b)
        .and_then(|_| stream.sync_all())
        .map_err(|_| IO)?;
    drop(stream);
    if load(&f, path, s)? != s.d {
        return Err("Backup verification failed");
    }
    Ok(f)
}

#[cfg(test)]
pub(crate) fn sample() -> State {
    let mut d = [0; 63];
    d[16] = 3;
    for (j, v) in [500u16, 1000, 1500].into_iter().enumerate() {
        for start in [4, 51] {
            let n = start + 2 * j;
            d[n..n + 2].copy_from_slice(&v.to_le_bytes());
        }
    }
    for n in 0..6 {
        d[20 + 4 * n] = 16 * n as u8
    }
    let mut info = [0; 63];
    info[..8].copy_from_slice(&ID);
    State { d, info }
}
#[cfg(test)]
mod tests {
    use super::*;
    use Edit::*;
    #[test]
    fn retry_only_one_missed_read() {
        for (first, expected, calls) in [
            (Ok(1), Ok(1), 1),
            (Err("Device changed"), Err("Device changed"), 1),
            (Err(WAKE), Ok(2), 2),
        ] {
            let mut n = 0;
            assert_eq!(
                retry_read(|| {
                    n += 1;
                    if n == 1 {
                        first
                    } else {
                        Ok(2)
                    }
                }),
                expected
            );
            assert_eq!(n, calls);
        }
        let mut n = 0;
        assert_eq!(
            retry_read(|| {
                n += 1;
                Err::<(), _>(WAKE)
            }),
            Err(WAKE)
        );
        assert_eq!(n, 2);
    }

    #[test]
    fn six_levels() {
        let mut d = sample().d;
        assert!(edit(d, &Levels(6)).is_err());
        for n in [10, 12, 14, 57, 59, 61] {
            d[n..n + 2].copy_from_slice(&3200u16.to_le_bytes());
        }
        let six = edit(d, &Levels(6)).unwrap();
        for i in 0..6 {
            let changed = edit(six, &LevelDpi(i, 42000)).unwrap();
            assert_eq!(dpi(&changed, i), 42000);
            assert_eq!(changed[2], six[2]);
            let selected = edit(changed, &Stage(i)).unwrap();
            for count in 1..=6 {
                assert!(valid(&edit(selected, &Levels(count)).unwrap()));
            }
        }
        assert!(edit(six, &LevelDpi(6, 800)).is_err());
        assert!(edit(six, &LevelDpi(2, 225)).is_err());
    }
    #[test]
    fn validate() {
        let d = sample().d;
        assert!(!valid(&[0; 63]));
        for i in 0..=255 {
            let mut x = d;
            x[2] = i;
            assert_eq!(valid(&x), i >> 4 < 6 && i & 15 < 3);
        }
        for bad in [
            Stage(3),
            Slot(3),
            Rate(6),
            Toggle(32),
            Edit::Sleep(61),
            Debounce(9),
            Dpi(0),
            Dpi(101),
            Mode(1),
            Lift(3),
            Button(0, 0, 4),
            Button(4, 8, 4),
            Button(4, 0, 70),
        ] {
            assert!(edit(d, &bad).is_err());
        }
        let mut s = sample();
        assert!(s.supported());
        s.info[7] += 1;
        assert!(!s.supported());
    }
    #[test]
    fn exact_edits() {
        let d = sample().d;
        for (e, pos, val) in [
            (Slot(2), 0, 2),
            (Stage(1), 2, 1),
            (Rate(4), 2, 64),
            (Toggle(8), 17, 8),
            (Edit::Sleep(5), 19, 5),
            (Debounce(4), 18, 4),
            (Mode(3), 17, 192),
            (Lift(1), 17, 1),
        ] {
            let a = edit(d, &e).unwrap();
            assert_eq!(a[pos], val);
            assert_eq!(a[20..], d[20..]);
        }
        let mut a = edit(d, &Stage(2)).unwrap();
        assert_eq!(&a[1..4], &[2, 2, 2]);
        a = edit(a, &Dpi(2100)).unwrap();
        assert_eq!(dpi(&a, 2), 2100);
        assert_eq!(a[8..10], a[55..57]);
        a[56] = 0;
        assert!(edit(a, &Dpi(3000)).is_err());
        for side in [3, 4] {
            let b = edit(d, &Button(side, 7, 69)).unwrap();
            let off = 20 + 4 * side as usize;
            assert_eq!(&b[off..off + 4], &[side << 4 | 2, 7, 69, 0]);
            assert_eq!(edit(b, &Button(side, 0, 0)).unwrap(), d);
            let mut c = d;
            c[off] |= 4;
            assert!(edit(c, &Button(side, 0, 0)).is_err());
        }
    }
    #[test]
    fn local_backups() {
        let s = sample();
        let dir = std::env::temp_dir().join(format!(
            "glidebind-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let file = save(&dir, "synthetic", &s, false).unwrap();
        assert_eq!(save(&dir, "synthetic", &s, false).unwrap(), file);
        assert_eq!(load(&file, "SYNTHETIC", &s), Ok(s.d));
        assert!(load(&file, "other", &s).is_err());
        let mut t = s;
        t.d[0] = 1;
        assert!(load(&file, "synthetic", &t).is_err());
        t = s;
        t.info[7] += 1;
        assert!(load(&file, "synthetic", &t).is_err());
        let mut encoded = fs::read(&file).unwrap();
        encoded[0] ^= 1;
        fs::write(&file, encoded).unwrap();
        assert!(load(&file, "synthetic", &s).is_err());
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
