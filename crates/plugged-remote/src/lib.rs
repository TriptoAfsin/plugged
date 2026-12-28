// SPDX-License-Identifier: AGPL-3.0-or-later

//! Remote hardware view (F45). Only an explicit Host or Guest session starts Iroh.

use std::{thread, time::Duration};

use iroh::{
    Endpoint, EndpointAddr, NetReportConfig, RelayMode, RelayUrl,
    dns::DnsResolver,
    endpoint::{RecvStream, presets},
};
use plugged_core::{Snapshot, i18n::tr};
use rand::Rng;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::watch,
    time::{sleep, timeout},
};

const ALPN: &[u8] = b"plugged/hardware/1";
const CONNECT: Duration = Duration::from_secs(30);
const MAX_FRAME: usize = 8 * 1024 * 1024;
const RESCAN: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Id,
    Relay,
    Passcode,
    Unreachable,
    Denied,
    Locked,
    Protocol,
    Disconnected,
}

impl Error {
    pub fn message(&self) -> &'static str {
        match self {
            Self::Id => tr("remote-error-id"),
            Self::Relay => tr("remote-error-relay"),
            Self::Passcode => tr("remote-error-code"),
            Self::Unreachable => tr("remote-error-network"),
            Self::Denied => tr("remote-error-denied"),
            Self::Locked => tr("remote-error-locked"),
            Self::Protocol => tr("remote-error-data"),
            Self::Disconnected => tr("remote-error-disconnected"),
        }
    }
}

pub enum Event {
    Waiting {
        id: String,
        passcode: String,
    },
    Connected(String),
    /// The Host should publish a fresh reading, before applying local preferences.
    Read,
    Snapshot(Box<Snapshot>, bool),
    Ended(Result<(), Error>),
}

#[derive(Serialize, Deserialize)]
struct Frame {
    snapshot: Snapshot,
    // This field is skipped in saved reports, but needed by the Board view.
    memory_slots: Option<usize>,
    live: bool,
}

pub struct Session {
    stop: watch::Sender<()>,
    updates: watch::Sender<Option<Frame>>,
    worker: thread::JoinHandle<()>,
}

impl Session {
    /// Supply the Host's ID to join, or None to share. Dropping the session
    /// cancels everything, including a pending connection or invitation.
    pub fn start(
        host: Option<&str>,
        passcode: &str,
        relay: &str,
        mut notify: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        let relay = parse_relay(relay)?;
        let target = host
            .map(|id| {
                let addr = EndpointAddr::new(id.trim().parse().map_err(|_| Error::Id)?);
                Ok(match &relay {
                    Some(url) => addr.with_relay_url(url.clone()),
                    None => addr,
                })
            })
            .transpose()?;
        let passcode = if target.is_none() && passcode.is_empty() {
            format!("{:010}", rand::rng().random_range(0..10_000_000_000_u64))
        } else if (8..=64).contains(&passcode.len())
            && passcode.bytes().all(|b| b.is_ascii_graphic())
        {
            passcode.to_owned()
        } else {
            return Err(Error::Passcode);
        };
        let (stop, cancel) = watch::channel(());
        let (updates, rx) = watch::channel(None);
        let worker = thread::Builder::new()
            .name("plugged-remote".into())
            .spawn(move || {
                let result = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| Error::Unreachable)
                    .and_then(|rt| {
                        rt.block_on(run(target, passcode, relay, rx, cancel, &mut notify))
                    });
                notify(Event::Ended(result));
            })
            .map_err(|_| Error::Unreachable)?;
        Ok(Self {
            stop,
            updates,
            worker,
        })
    }

    pub fn publish(&self, snapshot: Snapshot, live: bool) {
        self.updates.send_replace(Some(Frame {
            memory_slots: snapshot.memory_slots,
            snapshot,
            live,
        }));
    }

    pub fn rescan(&self) {
        self.updates.send_replace(None);
    }

    /// Ctrl+C must reach the network worker even during a blocking OS probe.
    pub fn interrupt_handler(&self) -> impl Fn() + Send + 'static {
        let stop = self.stop.clone();
        move || stop.send_replace(())
    }

    /// Give Iroh time to send the close before process exit.
    pub fn finish(self) {
        self.stop.send_replace(());
        let _ = self.worker.join();
    }
}

async fn run(
    target: Option<EndpointAddr>,
    passcode: String,
    relay: Option<RelayUrl>,
    updates: watch::Receiver<Option<Frame>>,
    mut cancel: watch::Receiver<()>,
    notify: &mut impl FnMut(Event),
) -> Result<(), Error> {
    let mut builder = if let Some(url) = relay {
        // Minimal has no public address publisher or resolver.
        Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::custom([url]))
            .ca_tls_config(iroh::tls::CaTlsConfig::system())
            .dns_resolver(
                DnsResolver::builder()
                    .with_system_defaults()
                    .disable_fallback()
                    .build(),
            )
    } else {
        Endpoint::builder(presets::N0)
    };
    if target.is_none() {
        builder = builder.alpns(vec![ALPN.to_vec()]);
    }
    let mut config = NetReportConfig::default();
    config.captive_portal_check = false;
    let endpoint = tokio::select! {
        biased;
        _ = cancel.changed() => return Ok(()),
        r = builder.net_report_config(config).bind() => r.map_err(|_| Error::Unreachable)?,
    };
    let connected = async {
        if let Some(addr) = target {
            join(&endpoint, addr, passcode, updates, notify).await
        } else {
            timeout(CONNECT, endpoint.online())
                .await
                .map_err(|_| Error::Unreachable)?;
            host_session(&endpoint, passcode, updates, notify).await
        }
    };
    let result = tokio::select! {
        biased;
        _ = cancel.changed() => Ok(()),
        result = connected => result,
    };
    endpoint.close().await;
    result
}

fn parse_relay(input: &str) -> Result<Option<RelayUrl>, Error> {
    let input = input.trim();
    if input.is_empty() {
        return Ok(None);
    }
    let url: RelayUrl = input.parse().map_err(|_| Error::Relay)?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !input.starts_with("https://")
        || input.contains(['\\', '@'])
        || input.contains(char::is_whitespace)
    {
        return Err(Error::Relay);
    }
    Ok(Some(url))
}

async fn check_passcode(recv: &mut RecvStream, passcode: &str) -> Result<bool, Error> {
    let len = recv.read_u8().await.map_err(|_| Error::Disconnected)?;
    let mut bytes = [0; 64];
    let Some(code) = bytes.get_mut(..usize::from(len)) else {
        return Ok(false);
    };
    recv.read_exact(code)
        .await
        .map_err(|_| Error::Disconnected)?;
    Ok(bool::from(code.ct_eq(passcode.as_bytes())))
}

async fn host_session(
    endpoint: &Endpoint,
    passcode: String,
    mut updates: watch::Receiver<Option<Frame>>,
    notify: &mut impl FnMut(Event),
) -> Result<(), Error> {
    notify(Event::Waiting {
        id: endpoint.id().to_string(),
        passcode: passcode.clone(),
    });
    let mut failures = 0;
    let (conn, mut send, mut recv) = loop {
        let incoming = endpoint.accept().await.ok_or(Error::Disconnected)?;
        let handshake = async {
            let conn = incoming.await.map_err(|_| Error::Disconnected)?;
            let (send, mut recv) = conn.accept_bi().await.map_err(|_| Error::Disconnected)?;
            let valid = check_passcode(&mut recv, &passcode).await?;
            Ok::<_, Error>((conn, send, recv, valid))
        };
        let Ok(Ok((conn, mut send, recv, valid))) =
            timeout(Duration::from_secs(10), handshake).await
        else {
            continue;
        };
        if valid {
            send.write_u8(1).await.map_err(|_| Error::Disconnected)?;
            break (conn, send, recv);
        }
        // Count the decision before waiting for any acknowledgement.
        failures += 1;
        let _ = send.write_u8(0).await;
        let _ = send.finish();
        let _ = timeout(Duration::from_secs(1), send.stopped()).await;
        if failures >= 5 {
            return Err(Error::Locked);
        }
    };
    drop(passcode);
    notify(Event::Connected(conn.remote_id().to_string()));
    notify(Event::Read);
    let requests = async {
        loop {
            sleep(Duration::from_millis(500)).await;
            if recv.read_u8().await.map_err(|_| Error::Disconnected)? != RESCAN {
                return Err(Error::Protocol);
            }
            notify(Event::Read);
        }
    };
    let snapshots = async {
        while updates.changed().await.is_ok() {
            let data = {
                let frame = updates.borrow_and_update();
                let Some(frame) = &*frame else { continue };
                serde_json::to_vec(frame).map_err(|_| Error::Protocol)?
            };
            if data.len() > MAX_FRAME {
                return Err(Error::Protocol);
            }
            send.write_u32(data.len() as u32)
                .await
                .map_err(|_| Error::Disconnected)?;
            send.write_all(&data)
                .await
                .map_err(|_| Error::Disconnected)?;
        }
        Ok(())
    };
    tokio::select! { r = requests => r, r = snapshots => r }
}

async fn join(
    endpoint: &Endpoint,
    addr: EndpointAddr,
    passcode: String,
    mut updates: watch::Receiver<Option<Frame>>,
    notify: &mut impl FnMut(Event),
) -> Result<(), Error> {
    let handshake = async {
        let conn = endpoint
            .connect(addr, ALPN)
            .await
            .map_err(|_| Error::Unreachable)?;
        let (mut send, mut recv) = conn.open_bi().await.map_err(|_| Error::Disconnected)?;
        send.write_u8(passcode.len() as u8)
            .await
            .map_err(|_| Error::Disconnected)?;
        send.write_all(passcode.as_bytes())
            .await
            .map_err(|_| Error::Disconnected)?;
        if recv.read_u8().await.map_err(|_| Error::Disconnected)? != 1 {
            return Err(Error::Denied);
        }
        Ok((conn, send, recv))
    };
    let (conn, mut send, mut recv) = timeout(CONNECT, handshake)
        .await
        .map_err(|_| Error::Unreachable)??;
    drop(passcode);
    notify(Event::Connected(conn.remote_id().to_string()));
    // A rescan must not cancel a partially received frame.
    let snapshots = async {
        loop {
            let size = recv.read_u32().await.map_err(|_| Error::Disconnected)? as usize;
            if size > MAX_FRAME {
                return Err(Error::Protocol);
            }
            let mut data = vec![0; size];
            recv.read_exact(&mut data)
                .await
                .map_err(|_| Error::Disconnected)?;
            let mut frame: Frame = serde_json::from_slice(&data).map_err(|_| Error::Protocol)?;
            frame.snapshot.memory_slots = frame.memory_slots;
            notify(Event::Snapshot(Box::new(frame.snapshot), frame.live));
        }
    };
    let requests = async {
        while updates.changed().await.is_ok() {
            send.write_u8(RESCAN)
                .await
                .map_err(|_| Error::Disconnected)?;
        }
        Ok(())
    };
    tokio::select! { r = requests => r, r = snapshots => r }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::{Bus, Device, Kind};

    #[test]
    fn validate_the_invitation_before_starting_iroh() {
        assert_eq!(parse_relay(""), Ok(None));
        let url = "https://localhost:8443";
        assert_eq!(parse_relay(url), Ok(Some(url.parse().unwrap())));
        for bad in [
            "http://localhost",
            "https://user@relay",
            "https://relay/?secret",
            "not a url",
        ] {
            assert_eq!(parse_relay(bad), Err(Error::Relay));
        }
        assert!(matches!(
            Session::start(Some("bad"), "12345678", "", |_| {}),
            Err(Error::Id)
        ));
        for bad in ["1234567", "with space", &"a".repeat(65)] {
            assert!(matches!(
                Session::start(None, bad, "", |_| {}),
                Err(Error::Passcode)
            ));
        }
    }

    // No public network or discovery in tests.
    async fn peers() -> (Endpoint, Endpoint, EndpointAddr) {
        let local = || {
            Endpoint::builder(presets::Minimal)
                .relay_mode(RelayMode::Disabled)
                .clear_ip_transports()
                .bind_addr("127.0.0.1:0")
                .unwrap()
        };
        let host = local().alpns(vec![ALPN.to_vec()]).bind().await.unwrap();
        let addr = EndpointAddr::new(host.id()).with_ip_addr(host.bound_sockets()[0]);
        (host, local().bind().await.unwrap(), addr)
    }

    #[tokio::test]
    async fn five_wrong_codes_end_the_invitation_without_reading_hardware() {
        let (host, guest, addr) = peers().await;
        let (_tx, rx) = watch::channel(None);
        let attempts = async {
            for _ in 0..5 {
                let (_tx, rx) = watch::channel(None);
                assert_eq!(
                    join(
                        &guest,
                        addr.clone(),
                        "wrong-code".into(),
                        rx,
                        &mut |_| panic!()
                    )
                    .await,
                    Err(Error::Denied)
                );
            }
        };
        let mut waiting = |event| assert!(matches!(event, Event::Waiting { .. }));
        let serve = host_session(&host, "right-code".into(), rx, &mut waiting);
        let (result, ()) = timeout(CONNECT, async { tokio::join!(serve, attempts) })
            .await
            .unwrap();
        assert_eq!(result, Err(Error::Locked));
    }

    #[tokio::test]
    async fn authenticated_guest_receives_live_raw_data_and_can_rescan() {
        let (host, guest, addr) = peers().await;
        let (tx, rx) = watch::channel(None);
        let (request, requests) = watch::channel(None);
        let mut request = Some(request);
        let mut readings = 0;
        let mut publish = |event| {
            if let Event::Read = event {
                readings += 1;
                let mut device = Device::new("os-id", "Drive", Kind::Storage, Bus::Usb);
                device.raw.push(("Serial".into(), "ABC".into()));
                tx.send_replace(Some(Frame {
                    snapshot: Snapshot {
                        devices: vec![device],
                        ..Snapshot::default()
                    },
                    memory_slots: Some(readings),
                    live: true,
                }));
            }
        };
        let mut received = 0;
        let mut receive = |event| {
            if let Event::Snapshot(snap, live) = event {
                received += 1;
                assert!(live);
                match received {
                    1 => {
                        assert_eq!(snap.memory_slots, Some(1));
                        assert_eq!(snap.device("os-id").unwrap().raw[0].1, "ABC");
                        // A device was unplugged without a Guest request.
                        tx.send_replace(Some(Frame {
                            snapshot: Snapshot::default(),
                            memory_slots: None,
                            live: true,
                        }));
                    }
                    2 => {
                        assert!(snap.devices.is_empty());
                        request.as_ref().unwrap().send_replace(None);
                    }
                    _ => {
                        assert_eq!(snap.memory_slots, Some(2));
                        request.take();
                    }
                }
            }
        };
        let result = timeout(CONNECT, async {
            tokio::select! {
                r = host_session(&host, "good-code".into(), rx, &mut publish) => panic!("{r:?}"),
                r = join(&guest, addr, "good-code".into(), requests, &mut receive) => r,
            }
        })
        .await
        .unwrap();
        assert_eq!(result, Ok(()));
        assert_eq!(received, 3);
    }
}
