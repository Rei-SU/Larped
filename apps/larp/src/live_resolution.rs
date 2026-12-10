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

#[test]
fn camera_aspect_follows_ultrawide_switch_and_returns_to_stock() {
    assert_eq!(camera_aspect((2560, 1440)).to_bits(), 0x3fe38e39);
    assert!((camera_aspect((3440, 1440)) - 2.388_889).abs() < 0.000_001);
    assert!((camera_aspect((5120, 1440)) - 3.555_556).abs() < 0.000_001);
    assert_eq!(camera_aspect((2560, 1440)).to_bits(), 0x3fe38e39);
}

const STOCK_ASPECT: f32 = f32::from_bits(0x3fe3_8e39);
const CAMERA_ASPECT_GETTER: usize = 0x0073_c0d0;
const CAMERA_ASPECT_CALLS: [usize; 5] = [
    0x0416_3225, 0x0417_98aa, 0x0417_ab11, 0x0418_aac9, 0x0419_3a69,
];
const TITLE_CAMERA_ASPECT: usize = 0x0801_3340;
const CAMERA_SETUP_ASPECT_LOADS: [(usize, [u8; 8]); 4] = [
    (0x0087_531b, [0xc5, 0xfa, 0x10, 0x35, 0x1d, 0xe0, 0x79, 0x07]),
    (0x058b_613c, [0xc5, 0xfa, 0x10, 0x15, 0xfc, 0xd1, 0x75, 0x02]),
    (0x05b6_d943, [0xc5, 0xfa, 0x10, 0x15, 0xf5, 0x59, 0x4a, 0x02]),
    (0x05b6_dafa, [0xc5, 0xfa, 0x10, 0x35, 0x3e, 0x58, 0x4a, 0x02]),
];
const PROJECTION_ASPECT: usize = 0x0416_3240;
const PROJECTION_ASPECT_BYTES: [u8; 8] = [0xc5, 0xc2, 0x59, 0x0d, 0x78, 0x6f, 0xff, 0x01];
static CAMERA_ASPECT_ADDRESS: AtomicUsize = AtomicUsize::new(0);

fn camera_aspect(size: (u32, u32)) -> f32 {
    if larp_hle::settings::ultrawide_resolution(size) {
        size.0 as f32 / size.1 as f32
    } else {
        STOCK_ASPECT
    }
}

/// Both the camera paths and the projection read the same aligned float.
/// The other callers of the title's 16:9 getter retain their stock value.
///
/// # Safety
/// The retail image is live at base and its threads have not started.
pub(crate) unsafe fn install_camera_aspect(hash: &str, base: usize) -> anyhow::Result<()> {
    anyhow::ensure!(hash == hooks::RETAIL_BUILD, "unsupported build for ultrawide camera");
    let calls = CAMERA_ASPECT_CALLS.map(|site| {
        let mut bytes = [0xe8; 5];
        let displacement = CAMERA_ASPECT_GETTER as i32 - (site as i32 + 5);
        bytes[1..].copy_from_slice(&displacement.to_le_bytes());
        (base + site, bytes)
    });
    let projection = base + PROJECTION_ASPECT;
    // SAFETY: the retail hash identifies these complete instructions in the mapped image.
    unsafe {
        for &(site, expected) in &calls {
            anyhow::ensure!(*(site as *const [u8; 5]) == expected, "unexpected camera call at {site:#x}");
        }
        for (site, expected) in CAMERA_SETUP_ASPECT_LOADS {
            anyhow::ensure!(*((base + site) as *const [u8; 8]) == expected, "unexpected camera setup load at {site:#x}");
        }
        anyhow::ensure!(
            *(projection as *const [u8; 8]) == PROJECTION_ASPECT_BYTES,
            "unexpected projection aspect load"
        );
    }

    let address = larp_loader::near_data(projection, size_of::<AtomicU32>())?;
    let displacement = i32::try_from(address as i64 - (projection + PROJECTION_ASPECT_BYTES.len()) as i64)?;
    let mut projection_bytes = PROJECTION_ASPECT_BYTES;
    projection_bytes[4..].copy_from_slice(&displacement.to_le_bytes());
    // push rax; movabs rax, address; vmovss xmm0, [rax]; pop rax; ret.
    // Like the original getter, this changes only the return register.
    let mut getter = vec![0x50, 0x48, 0xb8];
    getter.extend_from_slice(&(address as u64).to_le_bytes());
    getter.extend_from_slice(&[0xc5, 0xfa, 0x10, 0x00, 0x58, 0xc3]);
    // SAFETY: near_data returns aligned, writable process-lifetime memory.
    // All title instructions were checked above, and no title thread runs yet.
    unsafe {
        (address as *mut AtomicU32).write(AtomicU32::new(STOCK_ASPECT.to_bits()));
        for (site, expected) in calls {
            larp_loader::call_stub(site, &expected, &getter)?;
        }
        larp_loader::patch(projection, &PROJECTION_ASPECT_BYTES, &projection_bytes)?;
        // Gameplay camera setup consumes a separate cached aspect. The
        // title refreshes that cache from its 4:3 and 16:9 display presets.
        for (site, expected) in CAMERA_SETUP_ASPECT_LOADS {
            let stub = camera_setup_load(address, base + TITLE_CAMERA_ASPECT, expected[3] & 0x38);
            larp_loader::call_stub(base + site, &expected, &stub)?;
        }
    }
    CAMERA_ASPECT_ADDRESS.store(address, Ordering::Release);
    Ok(())
}

/// Load the selected aspect into the original instruction's XMM register.
fn camera_setup_load(address: usize, stock: usize, destination: u8) -> Vec<u8> {
    // pushfq; push rax; movabs rax, address; cmp dword ptr [rax], 16:9.
    let mut code = vec![0x9c, 0x50, 0x48, 0xb8];
    code.extend_from_slice(&(address as u64).to_le_bytes());
    code.extend_from_slice(&[0x81, 0x38]);
    code.extend_from_slice(&STOCK_ASPECT.to_bits().to_le_bytes());
    // jne load; movabs rax, stock.
    code.extend_from_slice(&[0x75, 10, 0x48, 0xb8]);
    code.extend_from_slice(&(stock as u64).to_le_bytes());
    // vmovss xmmN, [rax]; pop rax; popfq; ret.
    code.extend_from_slice(&[0xc5, 0xfa, 0x10, destination, 0x58, 0x9d, 0xc3]);
    code
}

pub(crate) fn set_camera_aspect(size: (u32, u32)) {
    let address = CAMERA_ASPECT_ADDRESS.load(Ordering::Acquire);
    if address == 0 {
        return;
    }
    let aspect = camera_aspect(size);
    // SAFETY: installation published an aligned AtomicU32 that is never freed.
    let value = unsafe { &*(address as *const AtomicU32) };
    if value.swap(aspect.to_bits(), Ordering::AcqRel) != aspect.to_bits() {
        tracing::info!(width = size.0, height = size.1, aspect, "resolution: camera projection updated");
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
        set_camera_aspect((width, height));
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
    set_camera_aspect((width, height));
    hud_virtual::request_ui_recreate();
    Some((width, height))
}
