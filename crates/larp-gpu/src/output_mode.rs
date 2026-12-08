//! The output mode and the sizes of the display planes composited into it
//! are independent. In particular a 1080p scene can carry a 4K UI plane.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

type Size = (u32, u32);
static SELECTED: OutputMode = OutputMode(AtomicU64::new(0));
static MAX_IMPLICIT: OnceLock<Size> = OnceLock::new();

#[derive(Default)]
struct OutputMode(AtomicU64);

impl OutputMode {
    fn set(&self, width: u32, height: u32) {
        if width != 0 && height != 0 {
            self.0.store(u64::from(width) | (u64::from(height) << 32), Ordering::Release);
        }
    }

    fn get(&self) -> Option<Size> {
        let value = self.0.load(Ordering::Acquire);
        (value != 0).then_some((value as u32, (value >> 32) as u32))
    }
}

/// Publish a matching output size at startup or after the title has reset.
pub fn set_present_size(width: u32, height: u32) {
    SELECTED.set(width, height);
}

/// Caps implicit swapchain sizing (used when no explicit resolution was requested)
/// so a high-res UI overlay plane does not inflate a default Series S swapchain to 4K.
pub fn set_default_present_cap(width: u32, height: u32) {
    if width != 0 && height != 0 {
        let _ = MAX_IMPLICIT.set((width, height));
    }
}

pub(crate) fn for_planes(scene: Size, overlays: impl Iterator<Item = Size>) -> Size {
    resolve(SELECTED.get(), MAX_IMPLICIT.get().copied(), scene, overlays)
}

fn resolve(selected: Option<Size>, cap: Option<Size>, scene: Size, overlays: impl Iterator<Item = Size>) -> Size {
    selected.unwrap_or_else(|| {
        let (w, h) = overlays.fold(scene, |(w, h), (x, y)| (w.max(x), h.max(y)));
        match cap {
            Some((cw, ch)) => (w.min(cw), h.min(ch)),
            None => (w, h),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_output_can_change_between_presents() {
        let mode = OutputMode::default();
        assert_eq!(mode.get(), None);
        mode.set(1920, 1080);
        assert_eq!(mode.get(), Some((1920, 1080)));
        mode.set(3840, 2160);
        assert_eq!(mode.get(), Some((3840, 2160)));
        mode.set(0, 2160);
        assert_eq!(mode.get(), Some((3840, 2160)));
    }

    #[test]
    fn menus_gameplay_and_hud_toggles_do_not_resize_an_explicit_output() {
        let hd = (1920, 1080);
        let uhd = (3840, 2160);
        for output in [hd, (2560, 1440), uhd] {
            for (scene, planes) in [(uhd, &[][..]), (hd, &[uhd][..]), (hd, &[][..])] {
                assert_eq!(resolve(Some(output), None, scene, planes.iter().copied()), output);
            }
        }
    }

    #[test]
    fn without_a_mode_the_title_still_sizes_the_display_with_all_its_planes() {
        assert_eq!(resolve(None, None, (1280, 720), [].into_iter()), (1280, 720));
        assert_eq!(resolve(None, None, (1920, 1080), [(3840, 2160)].into_iter()), (3840, 2160));
        assert_eq!(resolve(None, None, (1920, 1200), [(2560, 1080)].into_iter()), (2560, 1200));
    }

    #[test]
    fn series_s_default_cap_prevents_4k_ui_overlay_from_inflating_swapchain_but_preserves_explicit_mode() {
        let cap = Some((1920, 1080));
        assert_eq!(resolve(None, cap, (1920, 1080), [(3840, 2160)].into_iter()), (1920, 1080));
        assert_eq!(resolve(None, cap, (1280, 720), [].into_iter()), (1280, 720));
        assert_eq!(resolve(Some((2560, 1440)), cap, (2560, 1440), [(3840, 2160)].into_iter()), (2560, 1440));
    }
}
