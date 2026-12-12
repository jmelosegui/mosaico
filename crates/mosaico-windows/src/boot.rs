//! Which boot of the system this is, for
//! [`Enumerator::boot`](mosaico_core::tiler::Enumerator::boot).

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

/// The boot counter Windows keeps, one higher after every restart.
///
/// `BootId` under the prefetcher's parameters is written by the kernel at
/// startup and never while the system runs. `None` when it cannot be
/// read.
pub(crate) fn boot_id() -> Option<u64> {
    let mut value = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: RegGetValueW is a standard Win32 registry API. The key and
    // value names are null-terminated literals, and `value` holds the
    // `size` bytes a REG_DWORD takes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters"
            ),
            w!("BootId"),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut value).cast()),
            Some(&mut size),
        )
    };
    (status == ERROR_SUCCESS).then_some(u64::from(value))
}

#[cfg(test)]
#[path = "boot_tests.rs"]
mod tests;
