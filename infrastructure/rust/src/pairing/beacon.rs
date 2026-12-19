use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use iroh::EndpointId;
use tokio::net::UdpSocket;
use tokio::time::{Interval, MissedTickBehavior};

pub(crate) const BEACON_PORT: u16 = 47615;
const BEACON_PREFIX: &str = "callback-pair/1 ";
const BEACON_INTERVAL: Duration = Duration::from_secs(1);
const MAX_PACKET_BYTES: usize = 128;

pub(crate) struct Beacon {
    own: EndpointId,
    socket: UdpSocket,
    packet: String,
    targets: Vec<SocketAddr>,
    interval: Interval,
}

impl Beacon {
    pub(crate) async fn bind(
        own: &EndpointId,
        port: u16,
        extra_targets: &[SocketAddr],
    ) -> io::Result<Self> {
        let socket: UdpSocket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
        socket.set_broadcast(true)?;
        let broadcast: SocketAddr = SocketAddr::from((Ipv4Addr::BROADCAST, port));
        let mut interval: Interval = tokio::time::interval(BEACON_INTERVAL);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Ok(Self {
            own: *own,
            socket,
            packet: encode(own),
            targets: std::iter::once(broadcast)
                .chain(extra_targets.iter().copied())
                .collect(),
            interval,
        })
    }

    pub(crate) async fn next_peer(&mut self) -> io::Result<EndpointId> {
        let mut buffer: [u8; MAX_PACKET_BYTES] = [0; MAX_PACKET_BYTES];
        loop {
            tokio::select! {
                _ = self.interval.tick() => {
                    for target in &self.targets {
                        self.socket.send_to(self.packet.as_bytes(), target).await?;
                    }
                }
                received = self.socket.recv_from(&mut buffer) => {
                    let (length, source): (usize, SocketAddr) = received?;
                    let heard: Option<EndpointId> = buffer.get(..length).and_then(decode);
                    if let Some(peer) = heard.filter(|peer: &EndpointId| *peer != self.own) {
                        self.socket.send_to(self.packet.as_bytes(), source).await?;
                        return Ok(peer);
                    }
                }
            }
        }
    }
}

fn encode(id: &EndpointId) -> String {
    format!("{BEACON_PREFIX}{id}")
}

fn decode(packet: &[u8]) -> Option<EndpointId> {
    std::str::from_utf8(packet)
        .ok()?
        .strip_prefix(BEACON_PREFIX)?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use iroh::SecretKey;

    use super::*;

    #[test]
    fn beacons_round_trip_and_reject_other_packets() {
        let id: EndpointId = SecretKey::generate().public();
        assert_eq!(decode(encode(&id).as_bytes()), Some(id));
        assert_eq!(decode(b"callback-pair/2 abc"), None);
        assert_eq!(decode(&[0xff, 0xfe]), None);
    }
}
