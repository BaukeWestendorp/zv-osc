use std::{
    net::{Ipv4Addr, SocketAddrV4},
    sync::Arc,
};

use rosc::{OscBundle, OscMessage, OscPacket, OscType};
use tokio::{net::UdpSocket, sync::mpsc};
use zeevonk::{
    client::Client as ZeevonkClient,
    ident::Identifier,
    trigger::{Trigger, TriggerValue},
};

use crate::config::Config;
use crate::{Error, Result};

/// Client for interfacing with Zeevonk to send and receive OSC messages.
pub struct Client {
    /// Configuration for the client.
    config: Config,
}

impl Client {
    /// Creates a new [`Client`] with the  configuration.
    pub fn new(config: Config) -> Self {
        Self { config }
    }
    /// Returns the configuration for this client.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Runs the client, handling incoming OSC messages and Zeevonk triggers.
    pub async fn run(&mut self) -> Result<()> {
        // Bind a UDP socket for OSC communication.
        let address = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, self.config.osc.receive_port);
        let osc_socket = UdpSocket::bind(address).await.map_err(Error::Io)?;
        let osc_socket = Arc::new(osc_socket);

        // Connect to the Zeevonk server, and create a channel for handling incoming triggers.
        let (trigger_tx, mut trigger_rx) = mpsc::unbounded_channel();
        let mut zv_client = ZeevonkClient::new(self.config.client.id.to_owned());
        zv_client.on_trigger(move |client_id, trigger| {
            trigger_tx.send((client_id, trigger)).expect("trigger channel should not get closed");
        });
        zv_client.connect(&self.config.zeevonk.url).await.map_err(Error::ZeevonkClient)?;

        // A buffer for the incoming UDP packets.
        let mut buffer = [0u8; 2048];

        loop {
            tokio::select! {
                result = osc_socket.recv_from(&mut buffer) => {
                    match result {
                        Ok((size, _addr)) => {
                            if let Err(e) = self.handle_osc_packet(&buffer[..size], &zv_client).await {
                                log::error!("failed to handle OSC packet: {:?}", e);
                            }
                        }
                        Err(e) => {
                            log::error!("UDP receive error: {}", e);
                        }
                    }
                }
                Some((_client_id, trigger)) = trigger_rx.recv() => {
                    if let Err(e) = self.handle_trigger(trigger, &osc_socket).await {
                        log::error!("failed to handle trigger: {:?}", e);
                    }
                }
            }
        }
    }

    async fn handle_osc_packet(&self, data: &[u8], zv_client: &ZeevonkClient) -> Result<()> {
        match rosc::decoder::decode_udp(data) {
            Ok((_, OscPacket::Message(message))) => {
                self.handle_osc_message(message, zv_client).await?;
            }
            Ok((_, OscPacket::Bundle(bundle))) => {
                self.handle_osc_bundle(bundle, zv_client).await?;
            }
            Err(e) => {
                log::error!("failed to decode OSC packet: {}", e);
                return Err(Error::Osc(e));
            }
        }
        Ok(())
    }

    async fn handle_osc_bundle(
        &self,
        _bundle: OscBundle,
        _zv_client: &ZeevonkClient,
    ) -> Result<()> {
        // FIXME: Implement OSC bundle packets.
        log::warn!("OSC bundle packets not yet implemented!");
        Ok(())
    }

    async fn handle_osc_message(
        &self,
        message: OscMessage,
        zv_client: &ZeevonkClient,
    ) -> Result<()> {
        let trigger_id = Identifier::new(message.addr).map_err(|_| Error::InvalidIdentifier)?;
        let trigger_value = match message.args.first() {
            Some(OscType::Bool(v)) => TriggerValue::Boolean(*v),
            Some(OscType::Int(v)) => TriggerValue::Integer(*v as i64),
            Some(OscType::Float(v)) => TriggerValue::Float(*v as f64),
            _ => TriggerValue::Empty,
        };

        let trigger = Trigger::new(trigger_id, trigger_value);

        zv_client.send_trigger(trigger).await.map_err(Error::ZeevonkClient)?;

        Ok(())
    }

    async fn handle_trigger(&self, trigger: Trigger, osc_socket: &Arc<UdpSocket>) -> Result<()> {
        let addr = trigger.id().to_string();
        let args = match trigger.value() {
            TriggerValue::Empty => vec![],
            TriggerValue::Integer(v) => vec![OscType::Int(*v as i32)],
            TriggerValue::Float(v) => vec![OscType::Float(*v as f32)],
            TriggerValue::Boolean(v) => vec![OscType::Bool(*v)],
        };
        let packet = OscPacket::Message(OscMessage { addr, args });
        let bytes = rosc::encoder::encode(&packet).map_err(Error::Osc)?;
        osc_socket.send_to(&bytes, self.config.osc.host).await.map_err(Error::Io)?;
        Ok(())
    }
}
