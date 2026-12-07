//! Optional, user-supplied dlssg_for_sm86 bundle. Load before Streamline
//! initializes, since it checks GPU support during slInit.

use std::ffi::CStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

pub(super) fn load(dir: &Path) -> Result<()> {
    use larp_hle::slfg;

    let dir = std::path::absolute(dir).context("resolving the SM86 bundle directory")?;
    for file in [
        "dlssg_sm86.ini",
        r"dlssg_sm86\backend\sm86_backend.dll",
        r"dlssg_sm86\kernels\fg_kernels.dll",
        r"dlssg_sm86\runtime\nvngx_dlssg.dll",
    ] {
        let path = dir.join(file);
        ensure!(path.is_file(), "missing {}", path.display());
    }
    slfg::find_runtime()
        .map_err(|missing| anyhow::anyhow!("Streamline is missing {}", missing.file))?;

    let proxy = dir.join("version.dll");
    let bytes = std::fs::read(&proxy).with_context(|| format!("reading {}", proxy.display()))?;
    let image = larp_pe::ImageInfo::parse(&bytes).context("reading the SM86 proxy's exports")?;
    for name in ["DlssgProxy_Name", "DlssgProxy_Role"] {
        ensure!(
            image
                .exports
                .iter()
                .any(|export| export.name.as_deref() == Some(name) && export.rva.is_some()),
            "{} has no {name} export",
            proxy.display(),
        );
    }
    let (luid, sm) = cuda_adapter()?;
    let path: Vec<_> = proxy.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: the path is absolute and NUL-terminated. The proxy remains
    // loaded for the lifetime of the process because it installs hooks.
    let module = unsafe {
        LoadLibraryExW(
            path.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    ensure!(
        !module.is_null(),
        "loading {}: {}",
        proxy.display(),
        std::io::Error::last_os_error()
    );
    slfg::set_sm86_adapter(luid);
    tracing::info!(proxy = %proxy.display(), sm, luid = format_args!("{luid:016x}"), "DLSS-G SM86 add-on loaded before Streamline");
    Ok(())
}

fn cuda_adapter() -> Result<(u64, i32)> {
    // SAFETY: a terminated system DLL name. CUDA is used only to query the
    // adapter that the add-on uses, CUDA device zero.
    let driver = unsafe {
        LoadLibraryExW(
            windows_sys::w!("nvcuda.dll"),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    ensure!(
        !driver.is_null(),
        "loading nvcuda.dll: {}",
        std::io::Error::last_os_error()
    );
    let result = cuda_device_zero(driver);
    // SAFETY: owns the reference above. No CUDA handles or function pointers escape.
    unsafe { FreeLibrary(driver) };
    result
}

fn cuda_device_zero(driver: HMODULE) -> Result<(u64, i32)> {
    let export = |name: &CStr| {
        // SAFETY: the loaded CUDA driver and a terminated export name.
        unsafe { GetProcAddress(driver, name.as_ptr().cast()) }
            .ok_or_else(|| anyhow::anyhow!("CUDA driver has no {}", name.to_string_lossy()))
    };
    // SAFETY: the CUDA Driver API exports, with their Windows signatures.
    let init: unsafe extern "system" fn(u32) -> i32 =
        unsafe { std::mem::transmute(export(c"cuInit")?) };
    let get_device: unsafe extern "system" fn(*mut i32, i32) -> i32 =
        unsafe { std::mem::transmute(export(c"cuDeviceGet")?) };
    let attribute: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 =
        unsafe { std::mem::transmute(export(c"cuDeviceGetAttribute")?) };
    let get_luid: unsafe extern "system" fn(*mut u8, *mut u32, i32) -> i32 =
        unsafe { std::mem::transmute(export(c"cuDeviceGetLuid")?) };
    let check = |code: i32, call: &str| {
        ensure!(code == 0, "{call} failed with CUDA status {code}");
        Ok(())
    };
    let (mut device, mut major, mut minor, mut node) = (0, 0, 0, 0);
    let mut luid = [0u8; 8];
    const COMPUTE_CAPABILITY_MAJOR: i32 = 75;
    const COMPUTE_CAPABILITY_MINOR: i32 = 76;
    // SAFETY: all outputs point to writable values of the required sizes.
    unsafe {
        check(init(0), "cuInit")?;
        check(get_device(&mut device, 0), "cuDeviceGet(0)")?;
        check(
            attribute(&mut major, COMPUTE_CAPABILITY_MAJOR, device),
            "cuDeviceGetAttribute(major)",
        )?;
        check(
            attribute(&mut minor, COMPUTE_CAPABILITY_MINOR, device),
            "cuDeviceGetAttribute(minor)",
        )?;
        let sm = major * 10 + minor;
        ensure!(
            matches!(sm, 75 | 86),
            "CUDA device 0 is SM{sm}; SM75 or SM86 is required"
        );
        check(
            get_luid(luid.as_mut_ptr(), &mut node, device),
            "cuDeviceGetLuid",
        )?;
        Ok((u64::from_le_bytes(luid), sm))
    }
}
