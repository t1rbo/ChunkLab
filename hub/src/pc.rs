use super::*;
use std::{
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE},
    Storage::FileSystem::GetDiskFreeSpaceExW,
    System::{
        Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    },
};

fn label(data: &[u16]) -> String {
    String::from_utf16_lossy(data.split(|n| *n == 0).next().unwrap_or_default())
        .trim()
        .to_string()
}
fn cpu() -> String {
    let mut buf = [0u16; 256];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            windows_sys::w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
            windows_sys::w!("ProcessorNameString"),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status == 0 {
        label(&buf)
    } else {
        "Не определён".into()
    }
}
fn graphics() -> Vec<String> {
    let mut names = vec![];
    for i in 0..64 {
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if unsafe { EnumDisplayDevicesW(null(), i, &mut device, 0) } == 0 {
            break;
        }
        let name = label(&device.DeviceString);
        if device.StateFlags & DISPLAY_DEVICE_ACTIVE != 0
            && !name.is_empty()
            && !names.contains(&name)
        {
            names.push(name)
        }
    }
    names
}

#[derive(serde::Serialize, Debug)]
pub struct Plan {
    pub ram: u32,
    distance: u32,
    fancy: bool,
    particles: u32,
    name: &'static str,
}
fn plan(total: u64, free: u64, threads: usize, gpu: &str) -> Plan {
    // MiB. Leave at least half of physical RAM to Windows and other apps.
    let ram = (total / 2048)
        .min(free.saturating_sub(768) / 1024)
        .clamp(1, 6) as u32;
    let g = gpu.to_lowercase();
    let dedicated = ["geforce", "radeon rx", "arc(tm) a", "arc b"]
        .iter()
        .any(|s| g.contains(s));
    if ram < 3 || threads < 4 || g.is_empty() || g.contains("basic display") {
        Plan {
            ram,
            distance: 5,
            fancy: false,
            particles: 2,
            name: "Экономный",
        }
    } else if dedicated && ram >= 5 && threads >= 8 {
        Plan {
            ram,
            distance: 12,
            fancy: true,
            particles: 0,
            name: "Качество",
        }
    } else {
        Plan {
            ram: ram.min(4),
            distance: 8,
            fancy: false,
            particles: 1,
            name: "Баланс",
        }
    }
}
fn measure() -> (u64, u64, usize, Vec<String>, Plan) {
    let mut mem = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut mem) } != 0;
    let (total, free) = if ok {
        (mem.ullTotalPhys >> 20, mem.ullAvailPhys >> 20)
    } else {
        (0, 0)
    };
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let cards = graphics();
    let profile = plan(total, free, threads, &cards.join(" "));
    (total, free, threads, cards, profile)
}
pub fn recommended() -> Plan {
    measure().4
}

fn report(path: &Path) -> Value {
    let (total, free, threads, cards, profile) = measure();
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut disk = 0;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut disk, null_mut(), null_mut()) } != 0;
    json!({"cpu":cpu(),"threads":threads,"gpu":cards,"total":total,"free":free,
        "disk":ok.then_some(disk>>20),"plan":profile,"java":runtime::find(path).map(|(_,v)|v)})
}
#[tauri::command]
pub async fn diagnose(app: tauri::AppHandle) -> Result<Value, String> {
    let path = root(&app);
    fs::create_dir_all(&path).map_err(error)?;
    tokio::task::spawn_blocking(move || report(&path))
        .await
        .map_err(error)
}

pub fn tune(game: &Path, p: &Plan, replace: bool) -> Result<(), String> {
    let path = game.join("options.txt");
    if !replace && path.try_exists().map_err(error)? {
        return Ok(());
    }
    let old = match fs::read_to_string(&path) {
        Ok(text) => {
            install::save(&game.join("options.txt.chunklab-backup"), text.as_bytes())
                .map_err(error)?;
            text
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(error(e)),
    };
    let keys = ["renderDistance", "fancyGraphics", "particles"];
    let mut lines: Vec<_> = old
        .lines()
        .filter(|line| !keys.contains(&line.split(':').next().unwrap_or("")))
        .collect();
    if old.is_empty() {
        lines.push("version:1343")
    }
    let text = format!(
        "{}\nrenderDistance:{}\nfancyGraphics:{}\nparticles:{}\n",
        lines.join("\n"),
        p.distance,
        p.fancy,
        p.particles
    );
    install::save(&path, text.as_bytes()).map_err(error)
}
#[test]
fn profiles() {
    assert_eq!(plan(4096, 3100, 2, "Intel").distance, 5);
    assert_eq!(plan(16384, 9000, 8, "Intel UHD").distance, 8);
    assert_eq!(plan(32768, 14000, 16, "NVIDIA GeForce RTX").distance, 12);
    assert_eq!(plan(32768, 1200, 16, "NVIDIA GeForce RTX").ram, 1);
}
#[test]
fn preserves_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("options.txt");
    let before = "music:0.5\nrenderDistance:20\n";
    fs::write(&path, before).unwrap();
    let p = plan(4096, 3100, 2, "Intel");
    tune(dir.path(), &p, false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
    tune(dir.path(), &p, true).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join("options.txt.chunklab-backup")).unwrap(),
        before
    );
    let after = fs::read_to_string(path).unwrap();
    assert!(after.contains("music:0.5\nrenderDistance:5\n"));
    assert!(!after.contains("renderDistance:20"));
}
#[test]
#[ignore = "local hardware check"]
fn local_report() {
    println!("{}", report(&std::env::current_dir().unwrap()))
}
