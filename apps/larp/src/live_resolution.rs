//! Display presets share the legacy UI layout across the title's frame resets.
use crate::{hooks, hud_virtual};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);
static UI_POOL_SIZE: AtomicU32 = AtomicU32::new(0);
static BOOT_SETTINGS_APPLIED: AtomicBool = AtomicBool::new(false);
/// The title's display-configuration setter. The UI allocator copies the
/// dimensions from this configuration independently of the video block.
const SET_DISPLAY_SIZE: usize = 0x0247_8130;
const DISPLAY_SETTER_BYTES: [u8; 13] = [
    0x89, 0x0d, 0x96, 0xb7, 0x4c, 0x08, // mov [display width], ecx
    0x89, 0x15, 0x94, 0xb7, 0x4c, 0x08, // mov [display height], edx
    0xc3,
];

#[test]
fn standard_and_ultrawide_resets_use_matching_layouts() {
    for (size, ultrawide, pool_mib) in [
        ((1920, 1080), None, 82),
        ((2560, 1440), None, 94),
        ((3440, 1440), Some((3440, 1440)), 106),
        ((5120, 1440), Some((5120, 1440)), 124),
        ((3840, 2160), None, 128),
        ((1920, 1080), None, 82),
    ] {
        assert_eq!(reset_layout(size), (ultrawide, pool_mib << 20));
    }
}

/// Called after the settings and frame reset hooks, before the title runs.
pub(crate) fn install(hash: &str, base: usize, series_s: bool, initial: Option<(u32, u32)>) -> anyhow::Result<bool> {
    if hash != hooks::RETAIL_BUILD
        || !larp_hle::dlss::dlss_only()
        || !larp_hle::dlss::live()
        || !hooks::settings_apply_hooked()
        || initial.is_some_and(|size| !larp_hle::settings::live_resolution_supported(size))
    {
        return Ok(false);
    }
    // SAFETY: the build hash identifies this mapped retail executable.
    let setter = unsafe { ((base + SET_DISPLAY_SIZE) as *const [u8; DISPLAY_SETTER_BYTES.len()]).read_unaligned() };
    if setter != DISPLAY_SETTER_BYTES {
        tracing::warn!("resolution: the display-size setter differs from the verified entry");
        return Ok(false);
    }

    let (width, height) = initial.unwrap_or(if series_s { (1920, 1080) } else { (3840, 2160) });
    let (ultrawide, pool_size) = reset_layout((width, height));
    // SAFETY: the retail hash was checked and no title thread has started.
    let mode = ultrawide.map(|output| unsafe { hooks::sdr_mode_patch(base, output) }).transpose()?;
    UI_POOL_SIZE.store(pool_size, Ordering::Relaxed);
    let (pool, stock) = if series_s {
        (base + 0x0247_ad45, [0xb8, 0, 0, 0x20, 5])
    } else {
        (base + 0x0247_ad4a, [0xb9, 0, 0, 0, 4])
    };
    let stub = hooks::ui_pool_load_stub(&UI_POOL_SIZE as *const AtomicU32 as usize, series_s);
    // SAFETY: the exact retail image was verified and no title thread has
    // started. An idle UI compare hook retains the original comparison.
    let installed = unsafe {
        hud_virtual::install_ui_recreate(base).and_then(|()| {
            larp_loader::call_stub(pool, &stock, &stub)?;
            Ok(())
        })
    };
    if let Err(error) = installed {
        tracing::warn!(%error, "resolution: live mode unavailable");
        return Ok(false);
    }
    if let Some((address, stock, desired)) = mode {
        // SAFETY: checked above against the retail image, before execution.
        unsafe { larp_loader::patch(address, &stock, &desired)? };
    }
    larp_core::set_native_output(ultrawide);
    TITLE_BASE.store(base, Ordering::Release);
    larp_hle::settings::enable_live_resolution();
    Ok(true)
}

fn reset_layout(size: (u32, u32)) -> (Option<(u32, u32)>, u32) {
    let ultrawide = larp_hle::settings::ultrawide_resolution(size).then_some(size);
    (ultrawide, hooks::ui_pool_bytes_for(size.0, size.1))
}

/// The first applied block supplies actual startup dimensions even when
/// the user is using the title's own saved resolution.
pub(crate) unsafe fn boot_settings(settings: *const u8) {
    if TITLE_BASE.load(Ordering::Acquire) == 0 || BOOT_SETTINGS_APPLIED.swap(true, Ordering::Relaxed) {
        return;
    }
    // SAFETY: the caller provided the title's verified full settings block.
    let width = unsafe { settings.add(0x654).cast::<u32>().read_unaligned() };
    let height = unsafe { settings.add(0x658).cast::<u32>().read_unaligned() };
    if width != 0 && height != 0 {
        UI_POOL_SIZE.store(hooks::ui_pool_bytes_for(width, height), Ordering::Release);
    }
}

/// The renderer calls this before its first reset callback reads the video
/// block and before its later callback recreates the UI targets.
pub(crate) fn resetting() -> Option<(u32, u32)> {
    if !larp_hle::settings::resolution_pending() {
        return None;
    }
    let base = TITLE_BASE.load(Ordering::Acquire);
    if base == 0 {
        return None;
    }
    // SAFETY: this is the same verified getter the original reset callback
    // calls. The title's update thread is stopped at the renderer boundary.
    let video = unsafe {
        let settings: extern "system" fn() -> *mut u8 = std::mem::transmute(base + 0x0504_c1b0);
        settings()
    };
    if video.is_null() {
        return None;
    }
    let (width, height) = larp_hle::settings::take_live_resolution()?;
    // SAFETY: the update thread is stopped at the frame boundary. The
    // getter returned the current video block, and installation verified
    // the display setter's two stores and its calling convention.
    unsafe {
        video.add(0x204).cast::<u32>().write_unaligned(width);
        video.add(0x208).cast::<u32>().write_unaligned(height);
        let display: extern "system" fn(u32, u32) = std::mem::transmute(base + SET_DISPLAY_SIZE);
        display(width, height);
    }
    let (ultrawide, pool_size) = reset_layout((width, height));
    UI_POOL_SIZE.store(pool_size, Ordering::Release);
    larp_core::set_native_output(ultrawide);
    hud_virtual::request_ui_recreate();
    Some((width, height))
}
