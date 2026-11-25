mod device;
mod data;
mod broker;
mod network;
use crate::data::Data;
use crate::device::Device;
use crate::broker::Broker;
use crate::network::Network;
fn main() {
    const OUTPUT_DEVICE: bool = true;
    const INPUT_DEVICE: bool = false;

    let first_device: Device = Device::new(OUTPUT_DEVICE);
    let second_device: Device = Device::new(INPUT_DEVICE);

    let broker: Broker = Broker;
    let network: Network = Network::new();
}
