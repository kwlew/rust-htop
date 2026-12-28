use std::{ffi::OsString, path::Path};

use sysinfo::{InterfaceOperationalState, IpNetwork, Networks};

const SYS_NET: &str = "/sys/class/net";
const LOOPBACK: &str = "lo";

#[derive(Debug)]
pub struct InterfaceInfo {
    pub name: OsString,
    /// Virtual interfaces such as VPN tunnels often report `Unknown` while working.
    pub state: InterfaceOperationalState,
    pub addresses: Vec<IpNetwork>,
    /// Backed by a device, unlike tunnels and bridges, whose traffic is
    /// counted again on the physical interface that carries it.
    pub physical: bool,

    /// Bytes received since the previous update.
    pub received: u64,
    /// Bytes transmitted since the previous update.
    pub transmitted: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
}

pub struct NetworkInfo {
    source: Networks,
    /// Every interface except loopback, physical ones first, then by name.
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

    /// Bytes received and transmitted since the previous update, without
    /// counting tunnelled traffic twice.
    pub fn traffic(&self) -> (u64, u64) {
        let any_physical = self.interfaces.iter().any(|i| i.physical);
        self.interfaces
            .iter()
            .filter(|i| i.physical || !any_physical)
            .fold((0, 0), |(received, transmitted), i| {
                (received + i.received, transmitted + i.transmitted)
            })
    }

    fn snapshot(source: &Networks) -> Vec<InterfaceInfo> {
        let mut interfaces: Vec<_> = source
            .iter()
            .filter(|(name, _)| name.as_os_str() != LOOPBACK)
            .map(|(name, data)| InterfaceInfo {
                name: name.clone(),
                state: data.operational_state(),
                addresses: data.ip_networks().to_vec(),
                physical: Path::new(SYS_NET).join(name).join("device").exists(),
                received: data.received(),
                transmitted: data.transmitted(),
                total_received: data.total_received(),
                total_transmitted: data.total_transmitted(),
            })
            .collect();

        // sysinfo stores interfaces in a HashMap, so their order is random.
        interfaces.sort_unstable_by(|a, b| {
            b.physical
                .cmp(&a.physical)
                .then_with(|| a.name.cmp(&b.name))
        });
        interfaces
    }
}
