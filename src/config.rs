use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use zeevonk::ident::Identifier;

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// The main configuration.
pub struct Config {
    /// Configuration for this Zeevonk client.
    pub client: Client,
    /// Configuration for the Zeevonk server.
    pub zeevonk: Zeevonk,
    /// Configuration for OSC network settings.
    pub osc: OscConfig,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Configuration for this Zeevonk client.
pub struct Client {
    /// The client identifier.
    pub id: Identifier,
}

impl Default for Client {
    fn default() -> Self {
        Self { id: Identifier::new("zv-osc").unwrap() }
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Configuration for the Zeevonk server.
pub struct Zeevonk {
    /// The URL of the Zeevonk server.
    pub url: String,
}

impl Default for Zeevonk {
    fn default() -> Self {
        Self { url: "ws://127.0.0.1:7334".to_string() }
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Configuration for OSC network settings.
pub struct OscConfig {
    /// The OSC host address to send packets to.
    pub host: SocketAddr,
    /// The UDP port to receive OSC packets on.
    pub receive_port: u16,
}

impl Default for OscConfig {
    fn default() -> Self {
        Self {
            host: SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 9000)),
            receive_port: 9000,
        }
    }
}
