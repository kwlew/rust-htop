use std::ffi::OsString;

use sysinfo::{InterfaceOperationalState, IpNetwork, Networks};

const LOOPBACK: &str = "lo";

#[derive(Debug)]
pub struct InterfaceInfo {
    pub name: OsString,
    /// Virtual interfaces such as VPN tunnels often report `Unknown` while working.
    pub state: InterfaceOperationalState,
    pub addresses: Vec<IpNetwork>,

    /// Bytes received since the previous update.
    pub received: u64,
    /// Bytes transmitted since the previous update.
    pub transmitted: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
}

pub struct NetworkInfo {
    source: Networks,
    /// Every interface except loopback, sorted by name.
    pub interfaces: Vec<InterfaceInfo>,
}

impl NetworkInfo {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let source = Networks::new_with_refreshed_list()?;
        let interfaces = Self::snapshot(&source);

        Ok(Self { source, interfaces })
    }

    pub fn update(&mut self) {
        self.source.refresh(true);
        self.interfaces = Self::snapshot(&self.source);
    }

    fn snapshot(source: &Networks) -> Vec<InterfaceInfo> {
        let mut interfaces: Vec<_> = source
            .iter()
            .filter(|(name, _)| name.as_os_str() != LOOPBACK)
            .map(|(name, data)| InterfaceInfo {
                name: name.clone(),
                state: data.operational_state(),
                addresses: data.ip_networks().to_vec(),
                received: data.received(),
                transmitted: data.transmitted(),
                total_received: data.total_received(),
                total_transmitted: data.total_transmitted(),
            })
            .collect();

        // sysinfo stores interfaces in a HashMap, so their order is random.
        interfaces.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        interfaces
    }
}
