#![windows_subsystem = "windows"]
use std::os::windows::ffi::OsStringExt;
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    Win32::{
        System::{Com::*, LibraryLoader::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{GUID, HSTRING, Interface, PCWSTR, w},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const EXE: &str = "WhiteLauncher.exe";
const FILES: &[(usize, &str)] = &[
    (101, "LICENSE"),
    (102, "NOTICE.txt"),
    (103, "msvcp140.dll"),
    (104, "vcruntime140.dll"),
    (105, "vcruntime140_1.dll"),
    (106, EXE),
];

fn payload(id: usize) -> Result<&'static [u8]> {
    // Integer resource IDs, RT_RCDATA = 10. The main module stays loaded until exit.
    unsafe {
        let res = FindResourceW(
            None,
            PCWSTR(id as *const u16),
            PCWSTR(10usize as *const u16),
        );
        if res.is_invalid() {
            return Err(io::Error::last_os_error().into());
        }
        let len = SizeofResource(None, res) as usize;
        let ptr = LockResource(LoadResource(None, res)?);
        if ptr.is_null() || len == 0 {
            return Err("Missing installer data".into());
        }
        Ok(std::slice::from_raw_parts(ptr.cast(), len))
    }
}
fn matches_file(path: &Path, data: &[u8]) -> io::Result<bool> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    if file.metadata()?.len() != data.len() as u64 {
        return Ok(false);
    }
    let mut buf = [0; 65536];
    for chunk in data.chunks(buf.len()) {
        file.read_exact(&mut buf[..chunk.len()])?;
        if &buf[..chunk.len()] != chunk {
            return Ok(false);
        }
    }
    Ok(true)
}
fn write_file(path: &Path, data: &[u8]) -> io::Result<()> {
    if matches_file(path, data)? {
        return Ok(());
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = File::create_new(&temp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn install(dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    for &(id, name) in FILES {
        write_file(&dir.join(name), payload(id)?).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(dir.join(EXE))
}
fn folder(id: &GUID) -> Result<PathBuf> {
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let path = PathBuf::from(std::ffi::OsString::from_wide(raw.as_wide()));
        CoTaskMemFree(Some(raw.0.cast()));
        if !path.is_absolute() {
            return Err("Missing Windows folder".into());
        }
        Ok(path)
    }
}
fn shortcut(dir: &Path, exe: &Path, menu: &Path) -> Result<()> {
    let dest = menu.join("WhiteLauncher.lnk");
    if dest.exists() {
        return Ok(());
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe))?;
        link.SetWorkingDirectory(&HSTRING::from(dir))?;
        link.cast::<IPersistFile>()?
            .Save(&HSTRING::from(dest.as_path()), true)?;
    }
    Ok(())
}
fn wait_for_launcher(pid: u32) -> Result<()> {
    use windows::Win32::{
        Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, WAIT_OBJECT_0},
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    };
    if pid == 0 || pid == std::process::id() {
        return Err("Invalid launcher PID".into());
    }
    unsafe {
        let handle = match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(h) => h,
            Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        let status = WaitForSingleObject(handle, 120_000);
        CloseHandle(handle)?;
        if status != WAIT_OBJECT_0 {
            return Err("Close WhiteLauncher and retry the update.".into());
        }
    }
    Ok(())
}
fn run(verify: bool) -> Result<()> {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--update")) {
        wait_for_launcher(env::args().nth(2).ok_or("Missing launcher PID")?.parse()?)?;
    }
    if verify {
        let dir = env::current_exe()?.parent().unwrap().join("verify");
        fs::create_dir(&dir)?;
        let exe = install(&dir)?;
        fs::write(dir.join("NOTICE.txt"), b"repair test")?;
        install(&dir)?;
        shortcut(&dir, &exe, &dir)?;
        return Ok(());
    }
    let dir = folder(&FOLDERID_LocalAppData)?
        .join("Programs")
        .join("WhiteLauncher");
    let exe = install(&dir)?;
    if let Ok(menu) = folder(&FOLDERID_Programs) {
        let _ = shortcut(&dir, &exe, &menu);
    }
    Command::new(exe).current_dir(dir).spawn()?;
    Ok(())
}
fn main() {
    let verify = env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verify"));
    let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .map_err(Into::into)
        .and_then(|_| {
            let result = run(verify);
            unsafe { CoUninitialize() };
            result
        });
    if let Err(e) = result {
        if !verify {
            unsafe {
                let _ = MessageBoxW(
                    None,
                    &HSTRING::from(format!("WhiteLauncher\n{e}")),
                    w!("WhiteLauncher"),
                    MB_ICONERROR,
                );
            }
        }
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_waits_for_previous_process() {
        assert!(wait_for_launcher(0).is_err());
        assert!(wait_for_launcher(std::process::id()).is_err());
        let mut child = Command::new("cmd.exe").args(["/d", "/c", "exit", "0"]).spawn().unwrap();
        wait_for_launcher(child.id()).unwrap();
        assert!(child.try_wait().unwrap().unwrap().success());
    }
}
