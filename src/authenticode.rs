use anyhow::{bail, Context, Result};
use std::ffi::OsStr;
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::WinTrust::{
    WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO,
    WTD_CHOICE_FILE, WTD_REVOKE_WHOLECHAIN, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE,
};

/// Require a valid Authenticode signature before executing a downloaded helper.
///
/// The open file handle is passed to WinVerifyTrust so the bytes verified are
/// the same bytes held by the process, not a path that could be replaced.
pub fn verify_file(path: &Path) -> Result<()> {
    let file = File::open(path).with_context(|| {
        format!(
            "failed to open file for signature verification: {}",
            path.display()
        )
    })?;
    verify_with_handle(path, HANDLE(file.as_raw_handle()))
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}

fn verify_with_handle(path: &Path, handle: HANDLE) -> Result<()> {
    use std::mem::size_of;
    use windows::core::PCWSTR;

    let wide_path = wide(path.as_os_str());
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide_path.as_ptr()),
        hFile: handle,
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };
    data.Anonymous.pFile = &mut file_info;
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;

    let status = unsafe {
        WinVerifyTrust(
            HWND::default(),
            &mut action,
            &mut data as *mut _ as *mut std::ffi::c_void,
        )
    };

    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            HWND::default(),
            &mut action,
            &mut data as *mut _ as *mut std::ffi::c_void,
        );
    }

    if status == 0 {
        return Ok(());
    }
    let code = status as u32;
    let reason = match code {
        0x800B_0100 => "the file is not Authenticode-signed",
        0x800B_0109 => "the certificate chain is not trusted",
        0x800B_0101 => "the certificate has expired",
        0x800B_010C => "the certificate has been revoked",
        0x8009_6010 => "the file digest does not match the signature",
        0x800B_0003 => "the signature subject is not a file",
        _ => "signature validation failed",
    };
    bail!("Authenticode verification failed: {reason} (0x{code:08X})")
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_unsigned_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("unsigned.exe");
        std::fs::write(&path, b"MZ").unwrap();
        assert!(super::verify_file(&path).is_err());
    }
}
