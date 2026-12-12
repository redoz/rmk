#[cfg(not(feature = "_ble"))]
use embedded_io_async::{Read, Write};

#[cfg(feature = "dfu_split")]
pub use crate::split::dfu::UpdatePolicy;

/// Run the manager task of one serial split peripheral.
///
/// `matrix_config` describes the peripheral's matrix size and its position in the central's keymap.
///
/// BLE split peripherals are managed inside the BLE transport — pass one
/// [`PeripheralMatrixConfig`](crate::split::PeripheralMatrixConfig) per
/// peripheral to `BleTransport::new`.
#[cfg(not(feature = "_ble"))]
pub async fn run_peripheral_manager<S: Read + Write>(
    id: usize,
    receiver: S,
    matrix_config: crate::split::PeripheralMatrixConfig,
    #[cfg(feature = "dfu_split")] policy: crate::split::dfu::UpdatePolicy,
) {
    use super::driver::PeripheralManager;
    use super::serial::SerialSplitDriver;

    let mut receiver = receiver;
    info!("Running peripheral manager {}", id);

    // A session ends only on a link that reports losing its peripheral, and the next
    // one starts as soon as the link carries data again.
    loop {
        let peripheral_manager = PeripheralManager::new(
            SerialSplitDriver::new(&mut receiver),
            id,
            matrix_config,
            #[cfg(feature = "dfu_split")]
            policy,
        );
        crate::state::set_peripheral_connected(id, true);
        peripheral_manager.run().await;
        crate::state::set_peripheral_connected(id, false);
    }
}
