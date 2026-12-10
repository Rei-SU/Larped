//! Optional suppression of the retail title's film grain and vignette.
//! The title builds post-processing constants from these values once per
//! frame. Override them only while that builder reads them.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

use larp_game::settings::ScreenEffect;
use larp_loader::callhook::{self, Regs};

const BUILD_CALL: usize = 0x0162_dda4;
const BUILDER: usize = 0x0162_ddb0;
const VALUES: usize = 0x0ab4_8d40;
const VIGNETTE_TABLES: [usize; 2] = [0x0765_9a80, 0x0765_9b90];
const GRAIN_INDEX: usize = 0x28f;
const VIGNETTE_INDEX: usize = 0x2e5;
const GRADIENTS: [(usize, usize); 4] = [(0x2af, 9), (0x2bb, 6), (0x2c5, 9), (0x2d1, 6)];

const GRAIN_OFF: u8 = 1;
const VIGNETTE_OFF: u8 = 2;
static DISABLED: AtomicU8 = AtomicU8::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static RETURN_STUB: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn set(effect: ScreenEffect, off: bool) {
    let bit = match effect {
        ScreenEffect::FilmGrain => GRAIN_OFF,
        ScreenEffect::Vignette => VIGNETTE_OFF,
    };
    if off {
        DISABLED.fetch_or(bit, Ordering::Relaxed);
    } else {
        DISABLED.fetch_and(!bit, Ordering::Relaxed);
    }
}

pub(crate) fn status() -> String {
    if INSTALLED.load(Ordering::Acquire) {
        String::new()
    } else {
        larp_core::i18n::text("status.screen_effects_inactive").to_owned()
    }
}

// Requested vignettes have four 0x40-byte entries following a 0x10-byte
// header. Preserve the flag and strength fields in each entry.
type Vignettes = [[(u64, u32); 4]; 2];

struct Saved {
    return_to: u64,
    values: Vec<(usize, f32)>,
    vignettes: Option<Vignettes>,
}

thread_local! {
    static SAVED: RefCell<Saved> = const { RefCell::new(Saved::new()) };
}

impl Saved {
    const fn new() -> Self {
        Self { return_to: 0, values: Vec::new(), vignettes: None }
    }

    /// The supplied arrays must be the live title data or equivalent test buffers.
    unsafe fn suppress(&mut self, mask: u8, values: *mut f32, tables: [*mut u8; 2]) {
        let mut replace = |index: usize, value: f32| {
            // SAFETY: `values` holds the documented title indices.
            let at = unsafe { values.add(index) };
            self.values.push((index, unsafe { at.replace(value) }));
        };
        if mask & GRAIN_OFF != 0 {
            replace(GRAIN_INDEX, 0.0);
        }
        if mask & VIGNETTE_OFF != 0 {
            replace(VIGNETTE_INDEX, 0.0);
            for (first, len) in GRADIENTS {
                for index in first..first + len {
                    replace(index, 1.0);
                }
            }
            // SAFETY: the caller supplies both live vignette tables.
            self.vignettes = Some(tables.map(|table| unsafe {
                std::array::from_fn(|slot| {
                    let entry = table.add(0x10 + slot * 0x40);
                    let flag = entry.add(0x18).cast::<u64>();
                    let strength = entry.add(0x30).cast::<u32>();
                    let old = (flag.read_unaligned(), strength.read_unaligned());
                    flag.write_unaligned(0);
                    strength.write_unaligned(0);
                    old
                })
            }));
        }
    }

    /// Called with the same arrays as `suppress`.
    unsafe fn restore(&mut self, values: *mut f32, tables: [*mut u8; 2]) {
        // SAFETY: exactly the locations read by `suppress`.
        unsafe {
            for (index, value) in self.values.drain(..) {
                values.add(index).write(value);
            }
            if let Some(saved) = self.vignettes.take() {
                for (table, entries) in tables.into_iter().zip(saved) {
                    for (slot, (flag, strength)) in entries.into_iter().enumerate() {
                        let entry = table.add(0x10 + slot * 0x40);
                        entry.add(0x18).cast::<u64>().write_unaligned(flag);
                        entry.add(0x30).cast::<u32>().write_unaligned(strength);
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn before(regs: *mut Regs) {
    let mask = DISABLED.load(Ordering::Relaxed);
    if mask == 0 {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    let stub = RETURN_STUB.load(Ordering::Acquire);
    SAVED.with_borrow_mut(|saved| {
        if saved.return_to != 0 {
            return;
        }
        // SAFETY: the installer checks the call in the retail image. The
        // callbacks run around the builder on its rendering thread.
        unsafe {
            saved.suppress(
                mask,
                (base + VALUES) as *mut f32,
                VIGNETTE_TABLES.map(|rva| (base + rva) as *mut u8),
            );
            saved.return_to = (*regs).ret;
            (*regs).ret = stub as u64;
        }
    });
}

unsafe extern "C" fn after(_rax: u64, return_to: *mut u64) {
    let base = BASE.load(Ordering::Acquire);
    SAVED.with_borrow_mut(|saved| {
        // SAFETY: the return stub is set only after suppression on this thread.
        unsafe {
            saved.restore(
                (base + VALUES) as *mut f32,
                VIGNETTE_TABLES.map(|rva| (base + rva) as *mut u8),
            );
            *return_to = std::mem::take(&mut saved.return_to);
        }
    });
}

/// Installs the checked call hook around the game's post-processing builder.
///
/// # Safety
/// The caller has verified the retail title hash and its threads have not started.
pub unsafe fn install(base: usize) {
    let result = callhook::after_stub(after).and_then(|stub| {
        BASE.store(base, Ordering::Release);
        RETURN_STUB.store(stub, Ordering::Release);
        // SAFETY: the retail image is mapped and the loader validates the call.
        unsafe { callhook::redirect_call(base + BUILD_CALL, base + BUILDER, before) }
    });
    match result {
        Ok(()) => {
            INSTALLED.store(true, Ordering::Release);
            tracing::info!("screen effects: film grain and vignette controls are available");
        }
        Err(error) => tracing::warn!(%error, "screen effects: the post-processing hook could not be installed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_only_selected_effects_and_restores_title_state() {
        let original = [0.4; VIGNETTE_INDEX + 1];
        let original_tables = [[0x3f; 0x110]; 2];
        for mask in [0, GRAIN_OFF, VIGNETTE_OFF, GRAIN_OFF | VIGNETTE_OFF] {
            let mut values = original;
            let mut tables = original_tables;
            let [a, b] = &mut tables;
            let pointers = [a.as_mut_ptr(), b.as_mut_ptr()];
            let mut saved = Saved::new();
            unsafe { saved.suppress(mask, values.as_mut_ptr(), pointers) };
            assert_eq!(values[GRAIN_INDEX], if mask & GRAIN_OFF != 0 { 0.0 } else { 0.4 });
            assert_eq!(values[VIGNETTE_INDEX], if mask & VIGNETTE_OFF != 0 { 0.0 } else { 0.4 });
            assert_eq!(values[0x2bb], if mask & VIGNETTE_OFF != 0 { 1.0 } else { 0.4 });
            assert_eq!(values[0x2ba], 0.4);
            for table in &tables {
                if mask & VIGNETTE_OFF != 0 {
                    assert_eq!(&table[0x28..0x30], &[0; 8]);
                    assert_eq!(&table[0x100..0x104], &[0; 4]);
                    assert_eq!(table[0x30], 0x3f);
                } else {
                    assert_eq!(table, &original_tables[0]);
                }
            }
            unsafe { saved.restore(values.as_mut_ptr(), pointers) };
            assert_eq!(values, original);
            assert_eq!(tables, original_tables);
        }
    }
}
