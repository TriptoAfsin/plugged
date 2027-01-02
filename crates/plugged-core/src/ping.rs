// SPDX-License-Identifier: AGPL-3.0-or-later

//! The connection check (F67): which servers can be asked how far away they
//! are, and what a user's own address may be. Pure: plugged-probe sends the
//! echo requests. Off until the user picks a server.

use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};

/// A server in the list. Names are the services' own, so not in the catalogs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Server {
    /// Saved in the settings: don't change one.
    pub id: &'static str,
    pub group: Group,
    pub name: &'static str,
    pub host: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Public name servers, made to be asked by anyone.
    Internet,
    /// Epic's own addresses for measuring each region.
    Fortnite,
    /// Blizzard's own test addresses, those of them that answer.
    Overwatch,
    /// Amazon in the match servers' city: an estimate, shown with "~".
    ValorantRegion,
    /// Where Valorant's traffic enters Amazon's network, near the player:
    /// lower than the ping in a match.
    ValorantEntry,
    /// Amazon's regions, for games hosted there.
    Cloud,
}

impl Group {
    /// The number isn't the game's own: say so in the strip.
    pub fn estimate(self) -> bool {
        matches!(self, Group::ValorantRegion | Group::ValorantEntry)
    }
}

const fn s(id: &'static str, group: Group, name: &'static str, host: &'static str) -> Server {
    Server {
        id,
        group,
        name,
        host,
    }
}

const MUMBAI: &str = "dynamodb.ap-south-1.amazonaws.com";
const SINGAPORE: &str = "dynamodb.ap-southeast-1.amazonaws.com";
const TOKYO: &str = "dynamodb.ap-northeast-1.amazonaws.com";
const SEOUL: &str = "dynamodb.ap-northeast-2.amazonaws.com";
const SYDNEY: &str = "dynamodb.ap-southeast-2.amazonaws.com";
const FRANKFURT: &str = "dynamodb.eu-central-1.amazonaws.com";
const LONDON: &str = "dynamodb.eu-west-2.amazonaws.com";
const VIRGINIA: &str = "dynamodb.us-east-1.amazonaws.com";
const OREGON: &str = "dynamodb.us-west-2.amazonaws.com";
const SAO_PAULO: &str = "dynamodb.sa-east-1.amazonaws.com";

/// The built-in servers. Valve's (Counter-Strike 2, Dota 2, Deadlock) aren't
/// here: their list changes, and is read from Valve when one is chosen.
pub const SERVERS: &[Server] = &[
    s("cloudflare", Group::Internet, "Cloudflare", "1.1.1.1"),
    s("google", Group::Internet, "Google", "8.8.8.8"),
    s("quad9", Group::Internet, "Quad9", "9.9.9.9"),
    s("opendns", Group::Internet, "OpenDNS", "208.67.222.222"),
    s("adguard", Group::Internet, "AdGuard", "94.140.14.14"),
    s(
        "fortnite-asia",
        Group::Fortnite,
        "Asia",
        "ping-asia.ds.on.epicgames.com",
    ),
    s(
        "fortnite-oce",
        Group::Fortnite,
        "Oceania",
        "ping-oce.ds.on.epicgames.com",
    ),
    s(
        "fortnite-eu",
        Group::Fortnite,
        "Europe",
        "ping-eu.ds.on.epicgames.com",
    ),
    s(
        "fortnite-nae",
        Group::Fortnite,
        "NA East",
        "ping-nae.ds.on.epicgames.com",
    ),
    s(
        "fortnite-nac",
        Group::Fortnite,
        "NA Central",
        "ping-nac.ds.on.epicgames.com",
    ),
    s(
        "fortnite-naw",
        Group::Fortnite,
        "NA West",
        "ping-naw.ds.on.epicgames.com",
    ),
    s(
        "fortnite-br",
        Group::Fortnite,
        "Brazil",
        "ping-br.ds.on.epicgames.com",
    ),
    s("overwatch-eu", Group::Overwatch, "Europe", "185.60.112.157"),
    s("overwatch-tw", Group::Overwatch, "Taiwan", "5.42.161.129"),
    s("valorant-mumbai", Group::ValorantRegion, "Mumbai", MUMBAI),
    s(
        "valorant-singapore",
        Group::ValorantRegion,
        "Singapore",
        SINGAPORE,
    ),
    s("valorant-tokyo", Group::ValorantRegion, "Tokyo", TOKYO),
    s("valorant-seoul", Group::ValorantRegion, "Seoul", SEOUL),
    s("valorant-sydney", Group::ValorantRegion, "Sydney", SYDNEY),
    s(
        "valorant-frankfurt",
        Group::ValorantRegion,
        "Frankfurt",
        FRANKFURT,
    ),
    s("valorant-london", Group::ValorantRegion, "London", LONDON),
    s(
        "valorant-virginia",
        Group::ValorantRegion,
        "Virginia",
        VIRGINIA,
    ),
    s("valorant-oregon", Group::ValorantRegion, "Oregon", OREGON),
    s(
        "valorant-sao-paulo",
        Group::ValorantRegion,
        "São Paulo",
        SAO_PAULO,
    ),
    s(
        "valorant-entry-in",
        Group::ValorantEntry,
        "India",
        "75.2.66.166",
    ),
    s(
        "valorant-entry-sg",
        Group::ValorantEntry,
        "Singapore",
        "75.2.69.178",
    ),
    s("aws-mumbai", Group::Cloud, "AWS Mumbai", MUMBAI),
    s("aws-singapore", Group::Cloud, "AWS Singapore", SINGAPORE),
    s("aws-tokyo", Group::Cloud, "AWS Tokyo", TOKYO),
    s("aws-frankfurt", Group::Cloud, "AWS Frankfurt", FRANKFURT),
    s("aws-virginia", Group::Cloud, "AWS Virginia", VIRGINIA),
    s("aws-oregon", Group::Cloud, "AWS Oregon", OREGON),
    s("aws-sao-paulo", Group::Cloud, "AWS São Paulo", SAO_PAULO),
];

pub fn server(id: &str) -> Option<&'static Server> {
    SERVERS.iter().find(|s| s.id == id)
}

/// A game that runs on Valve's relay network, with its Steam app number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValveGame {
    pub id: &'static str,
    pub name: &'static str,
    pub app: u32,
}

pub const VALVE_GAMES: [ValveGame; 3] = [
    ValveGame {
        id: "cs2",
        name: "Counter-Strike 2",
        app: 730,
    },
    ValveGame {
        id: "dota2",
        name: "Dota 2",
        app: 570,
    },
    ValveGame {
        id: "deadlock",
        name: "Deadlock",
        app: 1422450,
    },
];

/// One of Valve's places, with the addresses that answer there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub relays: Vec<IpAddr>,
}

/// The places in the answer of Valve's `GetSDRConfig`, by name. Ones without
/// relays (only match servers) can't be asked; an address that isn't on the
/// internet is left out, whatever the list says.
pub fn valve_places(json: &str) -> Vec<Place> {
    #[derive(Deserialize)]
    struct List {
        pops: std::collections::BTreeMap<String, Pop>,
    }
    #[derive(Deserialize)]
    struct Pop {
        #[serde(default)]
        desc: String,
        #[serde(default)]
        relays: Vec<Relay>,
    }
    #[derive(Deserialize)]
    struct Relay {
        ipv4: Ipv4Addr,
    }
    let Ok(list) = serde_json::from_str::<List>(json) else {
        return Vec::new();
    };
    let mut places: Vec<Place> = list
        .pops
        .into_iter()
        .map(|(id, p)| Place {
            name: if p.desc.is_empty() {
                id.clone()
            } else {
                p.desc
            },
            id,
            relays: p
                .relays
                .iter()
                .map(|r| IpAddr::V4(r.ipv4))
                .filter(|ip| !reserved(*ip) && !inside(*ip))
                .collect(),
        })
        .filter(|p| !p.relays.is_empty())
        .collect();
    places.sort_by(|a, b| a.name.cmp(&b.name));
    places
}

/// What a request goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The home router: its address is asked of the system.
    Router,
    Host(Host),
    /// Looked up in Valve's list each time it starts.
    Valve {
        app: u32,
        place: String,
    },
}

pub const ROUTER: &str = "router";
pub const CUSTOM: &str = "custom";

/// Settings › Live stats › Ping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    /// One of `SERVERS`, `ROUTER`, `CUSTOM`, or "cs2/bom2": a Valve game and
    /// one of its places.
    pub server: String,
    /// That place's name, so it can be shown without asking Valve.
    pub place: String,
    /// One of `SECONDS`.
    pub seconds: u16,
    pub custom: Custom,
}

impl Default for Choice {
    fn default() -> Self {
        Choice {
            server: SERVERS[0].id.into(),
            place: String::new(),
            seconds: SECONDS[1],
            custom: Custom::default(),
        }
    }
}

impl Choice {
    /// The Valve game it's for, and the place.
    pub fn valve(&self) -> Option<(&'static ValveGame, &str)> {
        let (game, place) = self.server.split_once('/')?;
        let fine =
            (1..=8).contains(&place.len()) && place.bytes().all(|b| b.is_ascii_alphanumeric());
        let game = VALVE_GAMES.iter().find(|g| g.id == game)?;
        fine.then_some((game, place))
    }

    /// Where requests go; none when this version doesn't know the server, or
    /// the user's own address isn't confirmed.
    pub fn target(&self) -> Option<Target> {
        match self.server.as_str() {
            ROUTER => Some(Target::Router),
            CUSTOM => self.custom.allowed().map(Target::Host),
            id => match self.valve() {
                Some((game, place)) => Some(Target::Valve {
                    app: game.app,
                    place: place.into(),
                }),
                None => parse(server(id)?.host).ok().map(Target::Host),
            },
        }
    }

    pub fn is_custom(&self) -> bool {
        self.server == CUSTOM
    }

    pub fn estimate(&self) -> bool {
        server(&self.server).is_some_and(|s| s.group.estimate())
    }

    /// The server's own name, for the details; none for the router, which
    /// the catalogs name.
    pub fn name(&self) -> Option<String> {
        if self.is_custom() {
            return Some(self.custom.host.clone());
        }
        if let Some((game, place)) = self.valve() {
            let place = if self.place.is_empty() {
                place
            } else {
                &self.place
            };
            return Some(format!("{} · {place}", game.name));
        }
        let s = server(&self.server)?;
        Some(match s.group {
            Group::Internet | Group::Cloud => s.name.into(),
            Group::Fortnite => format!("Fortnite · {}", s.name),
            Group::Overwatch => format!("Overwatch 2 · {}", s.name),
            Group::ValorantRegion | Group::ValorantEntry => format!("Valorant · {}", s.name),
        })
    }
}

/// Seconds between requests. Never faster: these are other people's servers.
pub const SECONDS: [u16; 5] = [2, 5, 10, 30, 60];
/// A user's own address is asked at most this often.
pub const CUSTOM_MIN_SECONDS: u16 = 5;
/// Requests without an answer before asking only once a minute.
pub const GIVE_UP_AFTER: u32 = 5;
const SLOW_SECONDS: u16 = 60;

/// How long to wait before the next request.
pub fn wait_seconds(chosen: u16, custom: bool, missed: u32) -> u16 {
    if missed >= GIVE_UP_AFTER {
        return SLOW_SECONDS;
    }
    let least = if custom {
        CUSTOM_MIN_SECONDS
    } else {
        SECONDS[0]
    };
    chosen.clamp(least, SLOW_SECONDS)
}

/// A user's own server. It's asked only after they confirmed this very
/// address on this computer: one that came in with a copied settings file, or
/// a portable copy's folder, stays silent until they say yes here.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Custom {
    pub host: String,
    /// `seal` of the host the user said yes to.
    confirmed: String,
}

/// A number for this host, this computer and this account. It keeps a copied
/// file from counting as a yes; it's no secret. FNV-1a, so that it stays the
/// same in every version.
fn seal(host: &Host) -> String {
    let var = |k| std::env::var(k).unwrap_or_default();
    let text = format!("{host}\n{}\n{}", var("COMPUTERNAME"), var("USERNAME"));
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl Custom {
    /// The address to ask, if it's a fine one and the user said yes to it.
    pub fn allowed(&self) -> Option<Host> {
        let host = parse(&self.host).ok()?;
        (self.confirmed == seal(&host)).then_some(host)
    }

    /// The user said yes to this address.
    pub fn confirm(&mut self, host: &Host) {
        self.host = host.to_string();
        self.confirmed = seal(host);
    }

    /// An address that still waits for a yes.
    pub fn waiting(&self) -> Option<Host> {
        parse(&self.host).ok().filter(|_| self.allowed().is_none())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Host {
    Ip(IpAddr),
    Name(String),
}

impl std::fmt::Display for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Host::Ip(ip) => ip.fmt(f),
            Host::Name(n) => n.fmt(f),
        }
    }
}

/// Why an address isn't taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Empty,
    /// A link, a port, a path or a sign-in: only a plain name or number.
    NotPlain,
    BadName,
    /// This computer, a broadcast, a group or a reserved address.
    Reserved,
    /// A name that leads to an address inside a home or office network.
    LeadsInside,
}

/// Read what the user typed: an IP address or a full host name, alone.
pub fn parse(text: &str) -> Result<Host, Refused> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Refused::Empty);
    }
    if let Ok(ip) = text.parse::<IpAddr>() {
        return if reserved(ip) {
            Err(Refused::Reserved)
        } else {
            Ok(Host::Ip(ip))
        };
    }
    if text.contains(['/', ':', '@', '?', '#', '\\']) || text.contains(char::is_whitespace) {
        return Err(Refused::NotPlain);
    }
    let name = text.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = name.split('.').collect();
    let fine = |l: &&str| {
        (1..=63).contains(&l.len())
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    // The last part of a real name is never a number: "1.2.3" and "0x7f.1"
    // are odd spellings of addresses, which some systems accept.
    let number = |l: &str| l.starts_with("0x") || l.bytes().all(|b| b.is_ascii_digit());
    if name.len() > 253
        || labels.len() < 2
        || !labels.iter().all(fine)
        || labels.last().is_some_and(|l| number(l))
    {
        return Err(Refused::BadName);
    }
    if name.ends_with(".localhost") {
        return Err(Refused::Reserved);
    }
    Ok(Host::Name(name))
}

/// Checked again on the address itself each time a name was looked up: a name
/// can lead somewhere else later. A home address is only asked when it was
/// typed as a number.
pub fn may_ask(host: &Host, ip: IpAddr) -> Result<(), Refused> {
    if reserved(ip) {
        return Err(Refused::Reserved);
    }
    if matches!(host, Host::Name(_)) && inside(ip) {
        return Err(Refused::LeadsInside);
    }
    Ok(())
}

/// An IPv4 address written as IPv6, or that an IPv6 one leads to (NAT64,
/// 6to4), is judged as what it is.
fn plain(ip: IpAddr) -> IpAddr {
    let IpAddr::V6(v) = ip else { return ip };
    let pair = |a: u16, b: u16| IpAddr::V4(Ipv4Addr::from((u32::from(a) << 16) | u32::from(b)));
    match v.segments() {
        [0, 0, 0, 0, 0, 0 | 0xffff, a, b] => pair(a, b),
        [0x64, 0xff9b, 0, 0, 0, 0, a, b] => pair(a, b),
        [0x2002, a, b, ..] => pair(a, b),
        _ => ip,
    }
}

fn reserved(ip: IpAddr) -> bool {
    match plain(ip) {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            v.is_loopback()
                || v.is_link_local()
                || v.is_multicast()
                || v.is_broadcast()
                || v.is_documentation()
                || a == 0
                || a >= 240
                || (a, b, c) == (192, 0, 0)
                || (a == 198 && (b == 18 || b == 19))
                // A home network's own broadcast, in its usual size.
                || (inside(IpAddr::V4(v)) && v.octets()[3] == 255)
        }
        IpAddr::V6(v) => {
            // fec0::/10: once for inside a site.
            let site = v.segments()[0] & 0xffc0 == 0xfec0;
            v.is_multicast() || v.is_unicast_link_local() || site
        }
    }
}

fn inside(ip: IpAddr) -> bool {
    match plain(ip) {
        IpAddr::V4(v) => {
            let shared = Ipv4Addr::new(100, 64, 0, 0).to_bits() >> 22;
            v.is_private() || v.to_bits() >> 22 == shared
        }
        IpAddr::V6(v) => v.is_unique_local(),
    }
}

/// The last answers, for the strip and its details.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recent {
    last: std::collections::VecDeque<Option<u32>>,
    missed: u32,
}

impl Recent {
    const KEEP: usize = 20;

    /// One more: milliseconds, or none when no answer came.
    pub fn add(&mut self, ms: Option<u32>) {
        if self.last.len() == Self::KEEP {
            self.last.pop_front();
        }
        self.last.push_back(ms);
        self.missed = match ms {
            Some(_) => 0,
            None => self.missed.saturating_add(1),
        };
    }

    pub fn now(&self) -> Option<u32> {
        self.last.back().copied().flatten()
    }

    /// Percent of the last requests that weren't answered.
    pub fn lost(&self) -> Option<u8> {
        let n = self.last.len();
        let lost = self.last.iter().filter(|v| v.is_none()).count();
        (n > 0).then(|| (lost * 100 / n) as u8)
    }

    /// Requests without an answer since the last one that had one, also those
    /// no longer kept.
    pub fn missed(&self) -> u32 {
        self.missed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn built_in_servers_pass_their_own_rules() {
        let ids: HashSet<_> = SERVERS.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), SERVERS.len());
        for s in SERVERS {
            assert!(parse(s.host).is_ok(), "{}", s.host);
            assert_eq!(server(s.id), Some(s));
        }
        assert_eq!(server("gone"), None);
    }

    #[test]
    fn takes_plain_names_and_numbers() {
        let ok = |t: &str| parse(t).unwrap().to_string();
        assert_eq!(ok(" Play.Example.com. "), "play.example.com");
        assert_eq!(ok("192.168.1.1"), "192.168.1.1");
        assert_eq!(ok("2606:4700:4700::1111"), "2606:4700:4700::1111");
    }

    #[test]
    fn refuses_the_rest() {
        for (text, why) in [
            ("", Refused::Empty),
            ("https://example.com", Refused::NotPlain),
            ("example.com:27015", Refused::NotPlain),
            ("example.com/x", Refused::NotPlain),
            ("me@example.com", Refused::NotPlain),
            ("example.com & calc", Refused::NotPlain),
            ("server", Refused::BadName),
            ("-x.example.com", Refused::BadName),
            ("ex_ample;.com", Refused::BadName),
            ("127.1", Refused::BadName),
            ("0x7f.0x1", Refused::BadName),
            ("127.0.0.1", Refused::Reserved),
            ("a.localhost", Refused::Reserved),
            ("0.0.0.0", Refused::Reserved),
            ("255.255.255.255", Refused::Reserved),
            ("192.168.1.255", Refused::Reserved),
            ("224.0.0.1", Refused::Reserved),
            ("169.254.169.254", Refused::Reserved),
            ("::1", Refused::Reserved),
            ("::ffff:127.0.0.1", Refused::Reserved),
            ("ff02::1", Refused::Reserved),
        ] {
            assert_eq!(parse(text), Err(why), "{text}");
        }
        assert_eq!(
            parse(&format!("{}.com", "a".repeat(64))),
            Err(Refused::BadName)
        );
    }

    #[test]
    fn a_name_cant_lead_into_the_home_network() {
        let name = parse("play.example.com").unwrap();
        for ip in [
            "192.168.1.1",
            "10.0.0.5",
            "100.64.0.1",
            "fd00::1",
            "::ffff:10.0.0.5",
        ] {
            let ip = ip.parse().unwrap();
            assert_eq!(may_ask(&name, ip), Err(Refused::LeadsInside), "{ip}");
            assert_eq!(may_ask(&Host::Ip(ip), ip), Ok(()));
        }
        assert_eq!(
            may_ask(&name, "127.0.0.1".parse().unwrap()),
            Err(Refused::Reserved)
        );
        assert_eq!(may_ask(&name, "8.8.8.8".parse().unwrap()), Ok(()));
    }

    #[test]
    fn only_a_confirmed_address_is_asked() {
        let mut c = Custom {
            host: "play.example.com".into(),
            ..Default::default()
        };
        assert_eq!(c.allowed(), None);
        // As a file from elsewhere could have it.
        c.confirmed = "play.example.com".into();
        assert!(c.allowed().is_none() && c.waiting().is_some());
        c.confirm(&parse("play.example.com").unwrap());
        assert!(c.allowed().is_some() && c.waiting().is_none());
        c.host = "other.example.com".into();
        assert_eq!(c.allowed(), None);
    }

    #[test]
    fn ipv6_that_leads_to_ipv4_is_judged_as_that() {
        for a in [
            "::127.0.0.1",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::1",
            "fec0::1",
            "::",
            "::1",
        ] {
            assert_eq!(parse(a), Err(Refused::Reserved), "{a}");
        }
        let name = parse("play.example.com").unwrap();
        let ask = |ip: &str| may_ask(&name, ip.parse().unwrap());
        assert_eq!(ask("64:ff9b::c0a8:101"), Err(Refused::LeadsInside));
        assert_eq!(ask("64:ff9b::808:808"), Ok(()));
        assert_eq!(ask("2606:4700:4700::1111"), Ok(()));
    }

    #[test]
    fn counts_every_miss() {
        let mut r = Recent::default();
        (0..50).for_each(|_| r.add(None));
        assert_eq!((r.missed(), r.lost()), (50, Some(100)));
        r.add(Some(9));
        assert_eq!(r.missed(), 0);
    }

    #[test]
    fn reads_valves_list() {
        let json = r#"{"revision":1,"pops":{
            "sgp":{"desc":"Singapore","relays":[{"ipv4":"103.10.124.116","port_range":[1,2]}]},
            "bom2":{"desc":"Mumbai (India)","relays":[{"ipv4":"155.133.224.20"},{"ipv4":"10.0.0.1"}]},
            "eat":{"desc":"Wenatchee"},
            "bad":{"desc":"Inside","relays":[{"ipv4":"192.168.1.1"}]}},"success":true}"#;
        let p = valve_places(json);
        let ids: Vec<_> = p.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["bom2", "sgp"]);
        assert_eq!(p[0].relays.len(), 1);
        assert!(valve_places("<html>").is_empty());
    }

    #[test]
    fn a_choice_leads_to_a_target() {
        let c = |server: &str| Choice {
            server: server.into(),
            ..Default::default()
        };
        assert!(matches!(
            Choice::default().target(),
            Some(Target::Host(Host::Ip(_)))
        ));
        assert_eq!(c(ROUTER).target(), Some(Target::Router));
        assert_eq!(
            c("cs2/bom2").target(),
            Some(Target::Valve {
                app: 730,
                place: "bom2".into()
            })
        );
        assert_eq!(c("cs2/bom2").name().unwrap(), "Counter-Strike 2 · bom2");
        // An own address that wasn't confirmed, and ones nobody knows.
        for id in [CUSTOM, "cs2/../x", "chess/bom2", "later", ""] {
            assert_eq!(c(id).target(), None, "{id}");
        }
        assert!(c("valorant-mumbai").estimate() && !c("google").estimate());
    }

    #[test]
    fn slows_down_when_nobody_answers() {
        assert_eq!(wait_seconds(2, false, 0), 2);
        assert_eq!(wait_seconds(2, true, 0), CUSTOM_MIN_SECONDS);
        assert_eq!(wait_seconds(0, false, 0), 2);
        assert_eq!(wait_seconds(2, false, GIVE_UP_AFTER), 60);
        let mut r = Recent::default();
        assert_eq!((r.now(), r.lost()), (None, None));
        for ms in [Some(40), None, None, Some(45), None] {
            r.add(ms);
        }
        assert_eq!((r.now(), r.lost(), r.missed()), (None, Some(60), 1));
        for _ in 0..40 {
            r.add(Some(9));
        }
        assert_eq!((r.now(), r.lost()), (Some(9), Some(0)));
    }
}
