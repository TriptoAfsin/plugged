// SPDX-License-Identifier: AGPL-3.0-or-later

//! The connection check (F67): one echo request ("ping") at a time through
//! IP Helper's `IcmpSendEcho` and `Icmp6SendEcho2`, which need no rights and
//! no driver and change nothing. Who may be asked: plugged_core::ping.

use plugged_core::ping::{Host, Place, Target, may_ask, valve_places};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use windows::Win32::NetworkManagement::IpHelper::{
    GetBestRoute2, ICMP_ECHO_REPLY, ICMPV6_ECHO_REPLY_LH, Icmp6CreateFile, Icmp6SendEcho2,
    IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, MIB_IPFORWARD_ROW2,
};
use windows::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, IN6_ADDR, IN6_ADDR_0, SOCKADDR_IN6, SOCKADDR_INET,
};

/// How long an answer may take, in milliseconds.
const PATIENCE_MS: u32 = 1500;
/// Small, and the same for everyone: nothing about this computer.
const BODY: [u8; 16] = *b"Plugged ping    ";

/// The addresses to try for a target, checked: a name is looked up each
/// time, as it may lead somewhere else now. Blocks.
pub fn addresses(target: &Target) -> Vec<IpAddr> {
    match target {
        Target::Router => router().into_iter().collect(),
        Target::Host(h @ Host::Ip(ip)) => may_ask(h, *ip).map(|()| *ip).into_iter().collect(),
        Target::Host(h @ Host::Name(n)) => {
            let mut found: Vec<IpAddr> = (n.as_str(), 0)
                .to_socket_addrs()
                .map(|a| a.map(|a| a.ip()).collect())
                .unwrap_or_default();
            found.retain(|ip| may_ask(h, *ip).is_ok());
            found.sort_by_key(IpAddr::is_ipv6);
            found
        }
        Target::Valve { app, place } => places(*app)
            .into_iter()
            .find(|p| p.id == *place)
            .map(|p| p.relays)
            .unwrap_or_default(),
    }
}

/// Valve's places for a game, from Steam's public web API, with Windows' own
/// curl. Blocks; empty when it can't be reached.
pub fn places(app: u32) -> Vec<Place> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Some(root) = std::env::var_os("SystemRoot") else {
        return Vec::new();
    };
    std::process::Command::new(std::path::Path::new(&root).join(r"System32\curl.exe"))
        .creation_flags(CREATE_NO_WINDOW)
        .args(["--silent", "--fail", "--proto", "=https"])
        .args(["--max-time", "15", "--max-filesize", "1048576"])
        .args(["-H", "User-Agent: Plugged"])
        .arg(format!(
            "https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid={app}"
        ))
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| valve_places(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// The places with their answer times, nearest first: each asked once, all
/// at the same time. Ones that don't answer come last.
pub fn nearest(places: Vec<Place>) -> Vec<(Place, Option<u32>)> {
    let asked: Vec<_> = places
        .into_iter()
        .map(|p| {
            let ip = p.relays.first().copied();
            (p, std::thread::spawn(move || ip.and_then(echo)))
        })
        .collect();
    let mut out: Vec<_> = asked
        .into_iter()
        .map(|(p, t)| (p, t.join().ok().flatten()))
        .collect();
    out.sort_by_key(|(_, ms)| ms.unwrap_or(u32::MAX));
    out
}

/// The home router: where Windows would send what goes to the internet.
/// `GetBestRoute2` looks in the routing table and sends nothing.
#[allow(unsafe_code)]
pub fn router() -> Option<IpAddr> {
    let mut to = SOCKADDR_INET::default();
    to.Ipv4.sin_family = AF_INET;
    to.Ipv4.sin_addr = Ipv4Addr::new(1, 1, 1, 1).into();
    let (mut route, mut from) = (MIB_IPFORWARD_ROW2::default(), SOCKADDR_INET::default());
    // SAFETY: an IPv4 address of ours, and two structs of ours it writes to.
    unsafe { GetBestRoute2(None, 0, None, &to, 0, &mut route, &mut from) }
        .ok()
        .ok()?;
    // SAFETY: the next hop of an IPv4 route is an IPv4 address.
    let hop = Ipv4Addr::from(unsafe { route.NextHop.Ipv4.sin_addr });
    (!hop.is_unspecified()).then_some(IpAddr::V4(hop))
}

/// Milliseconds to an answer, or none. Blocks for `PATIENCE_MS` at most.
pub fn echo(ip: IpAddr) -> Option<u32> {
    match ip {
        IpAddr::V4(ip) => echo4(ip),
        IpAddr::V6(ip) => echo6(ip),
    }
}

/// Room for one reply, its body and an ICMP error (as the API asks), in
/// u64s so that it's aligned for the reply structs.
fn room(reply: usize) -> Vec<u64> {
    vec![0; (reply + BODY.len() + 8 + 64).div_ceil(8)]
}

#[allow(unsafe_code)]
fn echo4(ip: Ipv4Addr) -> Option<u32> {
    let mut reply = room(size_of::<ICMP_ECHO_REPLY>());
    // SAFETY: a handle of our own, closed below; the body and the reply
    // buffer are ours and passed with their lengths.
    unsafe {
        let h = IcmpCreateFile().ok()?;
        let n = IcmpSendEcho(
            h,
            u32::from_ne_bytes(ip.octets()),
            BODY.as_ptr().cast(),
            BODY.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            (reply.len() * 8) as u32,
            PATIENCE_MS,
        );
        let _ = IcmpCloseHandle(h);
        let r = &*reply.as_ptr().cast::<ICMP_ECHO_REPLY>();
        // Status 0: answered by the server, not by a router on the way.
        (n > 0 && r.Status == 0).then_some(r.RoundTripTime)
    }
}

#[allow(unsafe_code)]
fn echo6(ip: Ipv6Addr) -> Option<u32> {
    let address = |ip: Ipv6Addr| SOCKADDR_IN6 {
        sin6_family: AF_INET6,
        sin6_addr: IN6_ADDR {
            u: IN6_ADDR_0 { Byte: ip.octets() },
        },
        ..Default::default()
    };
    let (from, to) = (address(Ipv6Addr::UNSPECIFIED), address(ip));
    let mut reply = room(size_of::<ICMPV6_ECHO_REPLY_LH>());
    // SAFETY: as in `echo4`; both addresses outlive the call, which waits
    // for the answer as no event or callback is given.
    unsafe {
        let h = Icmp6CreateFile().ok()?;
        let n = Icmp6SendEcho2(
            h,
            None,
            None,
            None,
            &from,
            &to,
            BODY.as_ptr().cast(),
            BODY.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            (reply.len() * 8) as u32,
            PATIENCE_MS,
        );
        let _ = IcmpCloseHandle(h);
        let r = &*reply.as_ptr().cast::<ICMPV6_ECHO_REPLY_LH>();
        (n > 0 && r.Status == 0).then_some(r.RoundTripTime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::ping::parse;

    #[test]
    fn asks_this_computer() {
        // Not over the network, and not something a user can choose.
        assert!(echo(IpAddr::V4(Ipv4Addr::LOCALHOST)).is_some());
        assert!(echo(IpAddr::V6(Ipv6Addr::LOCALHOST)).is_some());
        let name = Target::Host(parse("127.0.0.1.invalid").unwrap());
        assert!(addresses(&name).is_empty());
    }

    /// Uses the network: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn asks_the_internet() {
        println!("router {:?}: {:?}", router(), router().and_then(echo));
        for s in plugged_core::ping::SERVERS {
            let ip = addresses(&Target::Host(parse(s.host).unwrap()));
            println!("{} {:?}", s.id, ip.first().copied().and_then(echo));
        }
        for (p, ms) in nearest(places(730)).iter().take(4) {
            println!("{} {ms:?}", p.name);
        }
    }
}
