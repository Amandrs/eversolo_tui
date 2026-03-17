use std::time::Duration;

use anyhow::Result;
use tracing::{debug, info, warn};

use mdns_sd::{ServiceDaemon, ServiceEvent};

#[derive(Debug)]
pub struct MdnsInfo {
    pub ip: String,
    pub port: u16,
    pub name: String,
    pub mac: String,
}

pub fn get_eversolo_info(delay: Duration) -> Result<MdnsInfo> {
    // Create a daemon
    let mdns = ServiceDaemon::new().expect("Failed to create daemon");

    // Browse for the service type
    let receiver = mdns
        .browse("_eversolo._tcp.local.")
        .expect("Failed to browse");

    let now = std::time::Instant::now();
    // let mut ip: String = "".to_string();
    // let mut port: u16 = 0;

    while let Ok(event) = receiver.recv() {
        match event {
            ServiceEvent::ServiceResolved(info) => {
                let ip = info.get_addresses_v4().iter().next().unwrap().to_string();
                let port = info.port;
                let name = info.get_property_val_str("name").unwrap().to_string();
                let mac = info.get_property_val_str("net_mac").unwrap().to_string();

                let mdns_info = MdnsInfo {
                    ip,
                    port,
                    name,
                    mac,
                };
                info!("Found eversolo player {:?}", mdns_info);
                let _ = mdns.shutdown();
                return Ok(mdns_info);
            }
            other_event => {
                debug!("At {:?}: {:?}", now.elapsed(), &other_event);
                if now.elapsed() > delay {
                    let _ = mdns.shutdown();
                    warn!("Timeout ({:?}) for finding an eversolo service", delay);
                }
            }
        }
    }
    let _ = mdns.shutdown();
    anyhow::bail!("Timeout for finding an eversolo service");
}

#[cfg(test)]
mod tests {

    // use futures_util::{pin_mut, stream::StreamExt};
    // use mdns::{Record, RecordKind};
    // use std::{net::IpAddr, time::Duration};
    use crate::mdns::get_eversolo_info;
    use std::time::Duration;

    // fn to_ip_addr(record: &Record) -> Option<IpAddr> {
    //     match record.kind {
    //         RecordKind::A(addr) => Some(addr.into()),
    //         RecordKind::AAAA(addr) => Some(addr.into()),
    //         _ => None,
    //     }
    // }

    // #[tokio::test]
    // async fn test_mdns() {
    //     const SERVICE_NAME: &'static str = "_eversolo._tcp.local";

    //     let stream = mdns::discover::all(SERVICE_NAME, Duration::from_secs(2))
    //         .unwrap()
    //         .listen();
    //     pin_mut!(stream);
    //     while let Some(Ok(response)) = stream.next().await {
    //         let addr = response.records().filter_map(self::to_ip_addr).next();

    //         if let Some(addr) = addr {
    //             println!("found cast device at {}", addr);
    //         } else {
    //             println!("cast device does not advertise address");
    //         }
    //     }

    //     assert!(false);
    // }

    #[test]
    fn test_get_eversolo_info() {
        let info = get_eversolo_info(Duration::from_secs(5));
        println!("{:?}", info);
        assert!(info.is_ok());
    }
}
