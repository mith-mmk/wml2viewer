use crate::dependent::normalize_locale_tag;
use crate::wml2_formats::associated_file_extensions;
use std::path::{Path, PathBuf};
use std::thread;
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::Storage::FileSystem::GetLogicalDrives;
use windows::Win32::System::Com::{
    CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOFX_RECYCLEONDELETE,
    FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, FileOperation,
    IFileOpenDialog, IFileOperation, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::HSTRING;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

const LOCALE_NAME_MAX_LENGTH: i32 = 85;
#[link(name = "Kernel32")]
unsafe extern "system" {
    fn GetUserDefaultLocaleName(locale_name: *mut u16, locale_name_count: i32) -> i32;
}

pub fn system_locale() -> Option<String> {
    let mut buf = [0_u16; LOCALE_NAME_MAX_LENGTH as usize];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), LOCALE_NAME_MAX_LENGTH) };
    if len > 1 {
        return String::from_utf16(&buf[..(len as usize - 1)])
            .ok()
            .map(|locale| normalize_locale_tag(Some(&locale)));
    }

    std::env::var("LC_ALL")
        .ok()
        .or_else(|| std::env::var("LANG").ok())
        .or_else(|| std::env::var("LANGUAGE").ok())
        .map(|locale| normalize_locale_tag(Some(&locale)))
}

pub fn locale_font_candidates(locale: &str) -> Vec<PathBuf> {
    let mut names = Vec::new();
    if locale.starts_with("ja") {
        names.extend([
            "YuGothM.ttc",
            "YuGothR.ttc",
            "YuGothB.ttc",
            "meiryo.ttc",
            "msgothic.ttc",
            "NotoSansJP-Regular.otf",
            "NotoSansCJK-Regular.ttc",
        ]);
    } else if locale.starts_with("zh") {
        names.extend([
            "msjh.ttc",
            "msyh.ttc",
            "NotoSansTC-Regular.otf",
            "NotoSansCJK-Regular.ttc",
        ]);
    } else if locale.starts_with("ko") {
        names.extend(["malgun.ttf", "NotoSansCJK-Regular.ttc"]);
    }
    resolve_font_candidates(&names)
}

pub fn emoji_font_candidates() -> Vec<PathBuf> {
    resolve_font_candidates(&["seguiemj.ttf", "seguisym.ttf"])
}

pub fn last_resort_font_candidates() -> Vec<PathBuf> {
    resolve_font_candidates(&[
        "segoeui.ttf",
        "seguisym.ttf",
        "arialuni.ttf",
        "arial.ttf",
        "consola.ttf",
    ])
}

fn resolve_font_candidates(file_names: &[&str]) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for root in windows_font_roots() {
        for name in file_names {
            paths.push(root.join(name));
        }
    }
    paths
}

fn windows_font_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        roots.push(
            PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    if let Some(windir) = std::env::var_os("WINDIR") {
        roots.push(PathBuf::from(windir).join("Fonts"));
    } else {
        roots.push(PathBuf::from(r"C:\Windows\Fonts"));
    }
    roots
}

const PROG_ID: &str = "wml2viewer.image";
const APPLICATION_KEY: &str = r"Applications\wml2viewer.exe";
pub fn available_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for index in 0..26_u8 {
        if (mask & (1_u32 << index)) != 0 {
            let letter = (b'A' + index) as char;
            roots.push(PathBuf::from(format!("{letter}:\\")));
        }
    }

    if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = PathBuf::from(home);
        if !roots.iter().any(|root| root == &home) {
            roots.push(home);
        }
    }

    roots
}

pub fn register_file_associations(
    exe_path: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (classes, _) = hkcu.create_subkey(r"Software\Classes")?;
    let command_line = format!("\"{}\" \"%1\"", exe_path.display());

    let (prog_id, _) = classes.create_subkey(PROG_ID)?;
    prog_id.set_value("", &"wml2viewer image")?;
    let (default_icon, _) = prog_id.create_subkey("DefaultIcon")?;
    default_icon.set_value("", &format!("{},0", exe_path.display()))?;
    let (prog_command, _) = prog_id.create_subkey(r"shell\open\command")?;
    prog_command.set_value("", &command_line)?;

    let (app_root, _) = classes.create_subkey(APPLICATION_KEY)?;
    let (supported_types, _) = app_root.create_subkey("SupportedTypes")?;
    let (open_command, _) = app_root.create_subkey(r"shell\open\command")?;
    open_command.set_value("", &command_line)?;

    for ext in associated_file_extensions() {
        supported_types.set_value(&ext, &"")?;

        let (open_with_progids, _) = classes.create_subkey(format!(r"{ext}\OpenWithProgids"))?;
        open_with_progids.set_value(PROG_ID, &"")?;

        let (open_with_list, _) = classes.create_subkey(format!(r"{ext}\OpenWithList"))?;
        open_with_list.set_value("wml2viewer.exe", &"")?;
    }

    Ok(())
}

pub fn clean_file_associations() -> Result<(), Box<dyn std::error::Error>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let classes = hkcu.open_subkey_with_flags(r"Software\Classes", KEY_READ | KEY_WRITE)?;

    let _ = classes.delete_subkey_all(PROG_ID);
    let _ = classes.delete_subkey_all(APPLICATION_KEY);

    for ext in associated_file_extensions() {
        if let Ok(key) =
            classes.open_subkey_with_flags(format!(r"{ext}\OpenWithProgids"), KEY_READ | KEY_WRITE)
        {
            let _ = key.delete_value(PROG_ID);
        }
        if let Ok(key) =
            classes.open_subkey_with_flags(format!(r"{ext}\OpenWithList"), KEY_READ | KEY_WRITE)
        {
            let _ = key.delete_value("wml2viewer.exe");
        }
    }

    Ok(())
}

pub fn pick_directory_dialog() -> Option<PathBuf> {
    thread::spawn(native_pick_directory_dialog)
        .join()
        .ok()
        .flatten()
}

fn native_pick_directory_dialog() -> Option<PathBuf> {
    unsafe {
        let init_result = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let needs_uninit = init_result.is_ok();

        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
                .ok()?;
            dialog.Show(None).ok()?;

            let item = dialog.GetResult().ok()?;
            let display_name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path = display_name.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(display_name.0 as _));
            path
        })();

        if needs_uninit {
            CoUninitialize();
        }

        result
    }
}

pub fn download_url_to_temp(url: &str) -> Option<PathBuf> {
    super::download_http_url(url)
}

fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

pub(crate) fn normalize_windows_shell_path(path: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(path)
        .ok()
        .or_else(|| std::fs::canonicalize(path).ok())?;
    Some(strip_verbatim_prefix(&abs))
}

fn move_to_trash_on_sta(shell_path: &Path, target_path: &Path) -> bool {
    unsafe {
        let init_result = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        if init_result == RPC_E_CHANGED_MODE {
            let shell_owned = shell_path.to_path_buf();
            let target_owned = target_path.to_path_buf();
            return thread::spawn(move || move_to_trash_on_sta(&shell_owned, &target_owned))
                .join()
                .ok()
                .unwrap_or(false);
        }
        let needs_uninit = init_result.is_ok();

        let result = (|| -> Option<bool> {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL).ok()?;
            let flags = FOF_ALLOWUNDO
                | FOF_NOCONFIRMATION
                | FOF_NOERRORUI
                | FOF_SILENT
                | FOFX_RECYCLEONDELETE;
            op.SetOperationFlags(flags).ok()?;
            let item: IShellItem =
                SHCreateItemFromParsingName(&HSTRING::from(shell_path.as_os_str()), None).ok()?;
            op.DeleteItem(&item, None).ok()?;
            op.PerformOperations().ok()?;
            let aborted = op.GetAnyOperationsAborted().ok()?.as_bool();
            Some(!aborted && !target_path.exists())
        })();

        if needs_uninit {
            CoUninitialize();
        }

        result.unwrap_or(false)
    }
}

pub fn move_to_trash(target_path: &Path) -> bool {
    let Some(shell_path) = normalize_windows_shell_path(target_path) else {
        return false;
    };
    move_to_trash_on_sta(&shell_path, target_path)
}

pub fn open_path_with_default_app(path: &Path) -> bool {
    let target = strip_verbatim_prefix(path);
    let result = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from("open"),
            &HSTRING::from(target.as_os_str()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    (result.0 as isize) > 32
}

#[cfg(test)]
mod tests {
    use super::{available_roots, normalize_windows_shell_path, strip_verbatim_prefix};
    use std::path::Path;

    #[test]
    fn strip_verbatim_prefix_handles_drive_and_unc_paths() {
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\C:\foo\bar.png")),
            Path::new(r"C:\foo\bar.png")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\UNC\server\share\a.png")),
            Path::new(r"\\server\share\a.png")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"C:\plain\path.png")),
            Path::new(r"C:\plain\path.png")
        );
    }

    #[test]
    fn normalize_windows_shell_path_returns_non_verbatim_absolute_path() {
        let normalized =
            normalize_windows_shell_path(Path::new(".")).expect("current dir should normalize");
        assert!(normalized.is_absolute());
        assert!(!normalized.to_string_lossy().starts_with(r"\\?\"));
    }

    #[test]
    fn available_roots_returns_at_least_one_drive_root() {
        let roots = available_roots();
        assert!(!roots.is_empty());
    }
}
