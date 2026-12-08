//! Work around the title's Series X range-allocator race. The slot resize
//! routine checks and updates a shared doubly-linked list in separate
//! critical sections; concurrent resizes can corrupt that list. A corrupted
//! list can hang at +0x2215c35 or later write through a null link at
//! +0x2215eca (game_scarlett_master.exe 1.0.2.1 image offsets).

use std::sync::atomic::{AtomicBool, AtomicUsize};

const SLOT_ENSURE: usize = 0xbc_0380;
const SLOT_ENSURE_PROLOGUE: [u8; 15] = [
    0x56, 0x57, 0x55, 0x53, // push rsi, rdi, rbp, rbx
    0x48, 0x83, 0xec, 0x28, // sub rsp, 0x28
    0x41, 0x8b, 0x68, 0x04, // mov ebp, dword ptr [r8+4]
    0x4c, 0x89, 0xc7, // mov rdi, r8
];

const LOCK_OBJ: usize = 0x76b_8e70;
const LOCK_FN: usize = 0x4b40;
const UNLOCK_FN: usize = 0x4d9_dab0;

const IS_FREE_NODE: usize = 0xad_52db;
const IS_FREE_NODE_HEAD: [u8; 9] = [0x66, 0x39, 0x0d, 0x4e, 0x9d, 0x5b, 0x08, 0x74, 0x0a];
const IS_FREE_NODE_FIXED: [u8; 9] = [0x66, 0x39, 0x0d, 0x4e, 0x9d, 0x5b, 0x08, 0x76, 0x0a];

type SlotEnsure = unsafe extern "system" fn(usize, u32, usize) -> usize;
type CriticalSection = unsafe extern "system" fn(usize);

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static GEOMETRY_LOGGED: AtomicBool = AtomicBool::new(false);

fn log_geometry_once(base: usize) {
    if GEOMETRY_LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    // SAFETY: these build-specific globals are in the live title image; the
    // hook only runs after the allocator has initialized them.
    let (capacity, watermark, head_a, head_b) = unsafe {
        (
            ((base + 0x908_f01c) as *const u32).read_volatile(),
            ((base + 0x908_f02e) as *const u16).read_volatile(),
            ((base + 0x908_f030) as *const u16).read_volatile(),
            ((base + 0x908_f032) as *const u16).read_volatile(),
        )
    };
    tracing::info!(
        capacity,
        watermark,
        head_a,
        head_b,
        adjacent_top_heads = head_a.checked_add(1) == Some(head_b)
            && u32::from(head_b) + 1 == capacity,
        "range allocator: initialized node capacity, watermark, and free-list heads"
    );
}

unsafe extern "system" fn serialized_slot_ensure(this: usize, size: u32, slot: usize) -> usize {
    let base = BASE.load(std::sync::atomic::Ordering::Relaxed);
    // SAFETY: the title image remains mapped, and the original trampoline is
    // installed before this hook can be reached.
    unsafe {
        let lock: CriticalSection = std::mem::transmute(base + LOCK_FN);
        let unlock: CriticalSection = std::mem::transmute(base + UNLOCK_FN);
        let original: SlotEnsure =
            std::mem::transmute(ORIGINAL.load(std::sync::atomic::Ordering::Relaxed));
        let object = base + LOCK_OBJ;
        log_geometry_once(base);
        lock(object);
        let result = original(this, size, slot);
        unlock(object);
        result
    }
}

/// Apply the title-build-specific allocator race and sentinel fixes before
/// any title code runs. Each patch checks the exact expected bytes first.
///
/// # Safety
/// `base..base+size` is the mapped title image and none of its code is running.
pub unsafe fn apply(base: usize, size: usize) {
    if SLOT_ENSURE + SLOT_ENSURE_PROLOGUE.len() > size
        || LOCK_OBJ + 32 > size
        || LOCK_FN + 16 > size
        || UNLOCK_FN + 16 > size
        || 0x908_f034 > size
    {
        tracing::warn!("range allocator: image is too small for the allocator fix");
        return;
    }

    BASE.store(base, std::sync::atomic::Ordering::Relaxed);
    // SAFETY: the image has not run yet; the signature and prologue are for
    // the identified Series X executable, and detour validates those bytes.
    match unsafe {
        crate::detour::detour(
            base + SLOT_ENSURE,
            &SLOT_ENSURE_PROLOGUE,
            &[],
            serialized_slot_ensure as *const () as usize,
            &ORIGINAL,
        )
    } {
        Ok(()) => tracing::info!("range allocator: slot resize serialized with allocator lock"),
        Err(error) => tracing::warn!(%error, "range allocator: slot resize was not hooked"),
    }

    if IS_FREE_NODE + IS_FREE_NODE_HEAD.len() > size {
        return;
    }
    // SAFETY: same pre-execution guarantee as above; patch checks the bytes
    // again and restores the original protection after writing.
    match unsafe {
        crate::detour::patch(
            base + IS_FREE_NODE,
            &IS_FREE_NODE_HEAD,
            &IS_FREE_NODE_FIXED,
        )
    } {
        Ok(()) => tracing::info!("range allocator: invalid free-list sentinel rejected"),
        Err(error) => tracing::warn!(%error, "range allocator: sentinel check was not patched"),
    }
}

