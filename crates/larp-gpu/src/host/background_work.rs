//! Explicit experiment for CPU time consumed by driver shader specialization.
//! Ordinary launches leave D3D12's background processing policy untouched.

use windows::{
    Win32::Graphics::Direct3D12::{
        D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK,
        D3D12_MEASUREMENTS_ACTION_KEEP_ALL, ID3D12Device, ID3D12Device6,
    },
    core::Interface,
};

pub(super) fn configure(device: &ID3D12Device) {
    if std::env::var("LARP_D3D12_BACKGROUND_WORK").as_deref() != Ok("off") {
        return;
    }
    // Mandatory pipeline creation still runs. This only asks the runtime to
    // stop optional background specialization; it neither changes shaders nor
    // discards the measurements already collected. Windows requires Developer
    // Mode for this request. Do not change that system setting or silently
    // substitute DISABLE_PROFILING_BY_SYSTEM when the request is refused.
    match disable(device) {
        Ok(()) => tracing::info!(
            "D3D12 background work: disabled for this device (explicit experiment; measurements retained)"
        ),
        Err(error) => {
            tracing::warn!(%error, "D3D12 background work: request refused; requires ID3D12Device6 and Windows Developer Mode; driver policy retained")
        }
    }
}

fn disable(device: &ID3D12Device) -> windows::core::Result<()> {
    let device: ID3D12Device6 = device.cast()?;
    // SAFETY: live device, documented enum values, and no event or output
    // pointers. The call changes only this device's runtime background policy.
    unsafe {
        device.SetBackgroundProcessingMode(
            D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK,
            D3D12_MEASUREMENTS_ACTION_KEEP_ALL,
            None,
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::{Direct3D::D3D_FEATURE_LEVEL_12_0, Direct3D12::*};

    #[test]
    #[ignore = "requires a D3D12 adapter and Windows Developer Mode"]
    fn background_work_can_be_disabled_and_restored_on_an_isolated_device() {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: creates a separate test device, never the running game's.
        unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.unwrap();
        let device = device.unwrap();
        disable(&device).unwrap();
        let device: ID3D12Device6 = device.cast().unwrap();
        // SAFETY: restore the default on the same live, isolated test device.
        unsafe {
            device.SetBackgroundProcessingMode(
                D3D12_BACKGROUND_PROCESSING_MODE_ALLOWED,
                D3D12_MEASUREMENTS_ACTION_KEEP_ALL,
                None,
                None,
            )
        }
        .unwrap();
    }
}
