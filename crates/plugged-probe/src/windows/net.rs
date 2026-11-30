// SPDX-License-Identifier: AGPL-3.0-or-later

//! Network links on Windows (F27): each adapter's negotiated speed, its
//! packet and error counters (IP Helper's `GetIfTable2`), wired duplex (WMI's
//! MSFT_NetAdapter) and Wi-Fi's rate, signal, channel and band (the WLAN API).
//! Every call here is a query; nothing configures an adapter.

use super::cm;
use plugged_core::{Device, Kind, NetLink};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::{
    MediaConnectStateConnected, NdisPhysicalMedium802_3, NdisPhysicalMediumNative802_11,
    NdisPhysicalMediumWirelessLan,
};
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_BSS_LIST, WLAN_CONNECTION_ATTRIBUTES, WLAN_INTERFACE_INFO_LIST, WlanCloseHandle,
    WlanEnumInterfaces, WlanFreeMemory, WlanGetNetworkBssList, WlanOpenHandle, WlanQueryInterface,
    dot11_BSS_type_any, wlan_interface_state_connected, wlan_intf_opcode_channel_number,
    wlan_intf_opcode_current_connection,
};
use windows::core::GUID;

/// One hardware interface from IP Helper.
struct Row {
    guid: GUID,
    description: String,
    wireless: bool,
    link: NetLink,
}

fn wide_str(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

/// Every physical wired and Wi-Fi interface. `GetIfTable2`: a query.
#[allow(unsafe_code)]
fn rows() -> Vec<Row> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: GetIfTable2 allocates the table and stores its pointer in our
    // local; it's freed with FreeMibTable below.
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return Vec::new();
    }
    let mut out = Vec::new();
    // SAFETY: the table holds NumEntries rows laid out after the count.
    let rows = unsafe {
        std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize)
    };
    for r in rows {
        let hardware = r.InterfaceAndOperStatusFlags._bitfield & 0x1 != 0;
        let filter = r.InterfaceAndOperStatusFlags._bitfield & 0x2 != 0;
        let wired = r.PhysicalMediumType == NdisPhysicalMedium802_3;
        let wireless = r.PhysicalMediumType == NdisPhysicalMediumNative802_11
            || r.PhysicalMediumType == NdisPhysicalMediumWirelessLan;
        if !hardware || filter || !(wired || wireless) {
            continue;
        }
        let up = r.MediaConnectState == MediaConnectStateConnected;
        let speed = r.ReceiveLinkSpeed.max(r.TransmitLinkSpeed);
        out.push(Row {
            guid: r.InterfaceGuid,
            description: wide_str(&r.Description),
            wireless,
            link: NetLink {
                interface: wide_str(&r.Alias),
                wireless,
                up,
                mbps: (up && speed > 0 && speed != u64::MAX).then_some(speed / 1_000_000),
                rx_packets: r.InUcastPkts + r.InNUcastPkts,
                tx_packets: r.OutUcastPkts + r.OutNUcastPkts,
                rx_errors: r.InErrors,
                tx_errors: r.OutErrors,
                ..Default::default()
            },
        });
    }
    // SAFETY: the pointer GetIfTable2 gave us, freed once.
    unsafe { FreeMibTable(table as *const _) };
    out
}

/// Wired duplex for every adapter, by interface GUID ("{...}", upper case),
/// from WMI's MSFT_NetAdapter.FullDuplex (what Get-NetAdapter shows). One
/// read-only WQL query in ROOT\StandardCimv2; Windows doesn't let other
/// programs ask the network driver itself.
#[allow(unsafe_code)]
fn duplex_by_guid() -> std::collections::HashMap<String, bool> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::System::Wmi::{
        IWbemClassObject, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
        WBEM_INFINITE, WbemLocator,
    };
    use windows::core::BSTR;
    let mut out = std::collections::HashMap::new();
    // SAFETY: COM for this (background) thread; an earlier initialisation in
    // another mode just returns an error we can ignore.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut run = || -> windows::core::Result<()> {
        // SAFETY: creating WMI's locator object, a documented COM class.
        let locator: IWbemLocator =
            unsafe { CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)? };
        // SAFETY: connecting to the local namespace; all arguments are owned.
        let services = unsafe {
            locator.ConnectServer(
                &BSTR::from(r"ROOT\StandardCimv2"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            )?
        };
        // WMI answers "access denied" until the connection says who's asking
        // (impersonation, the documented step for every WMI client).
        // SAFETY: setting the proxy's security on our own interface.
        unsafe {
            CoSetProxyBlanket(
                &services,
                10, // RPC_C_AUTHN_WINNT
                0,  // RPC_C_AUTHZ_NONE
                None,
                RPC_C_AUTHN_LEVEL_CALL,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            )?;
        }
        // SAFETY: a read-only WQL SELECT.
        let rows = unsafe {
            services.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT InterfaceGuid, FullDuplex FROM MSFT_NetAdapter"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )?
        };
        loop {
            let mut row: [Option<IWbemClassObject>; 1] = [None];
            let mut got = 0u32;
            // SAFETY: one object into a local array.
            let hr = unsafe { rows.Next(WBEM_INFINITE, &mut row, &mut got) };
            if hr.is_err() || got == 0 {
                break;
            }
            let Some(obj) = row[0].take() else { break };
            let mut guid = VARIANT::default();
            let mut full = VARIANT::default();
            // SAFETY: reading two properties into owned VARIANTs.
            unsafe {
                obj.Get(windows::core::w!("InterfaceGuid"), 0, &mut guid, None, None)?;
                obj.Get(windows::core::w!("FullDuplex"), 0, &mut full, None, None)?;
            }
            if let (Ok(g), Ok(f)) = (BSTR::try_from(&guid), bool::try_from(&full)) {
                out.insert(g.to_string().to_uppercase(), f);
            }
        }
        Ok(())
    };
    let _ = run();
    out
}

/// The Wi-Fi standard from DOT11_PHY_TYPE.
fn wifi_standard(phy: i32) -> Option<&'static str> {
    Some(match phy {
        4 => "802.11a",
        5 => "802.11b",
        6 => "802.11g",
        7 => "Wi-Fi 4 (802.11n)",
        8 => "Wi-Fi 5 (802.11ac)",
        10 => "Wi-Fi 6 (802.11ax)",
        11 => "Wi-Fi 7 (802.11be)",
        _ => return None,
    })
}

fn band(khz: u32) -> Option<String> {
    let mhz = khz / 1000;
    Some(
        match mhz {
            2400..=2500 => "2.4 GHz",
            4900..=5900 => "5 GHz",
            5925..=7125 => "6 GHz",
            _ => return None,
        }
        .into(),
    )
}

/// Fill in Wi-Fi details for the connected wireless rows. The WLAN API:
/// open a client handle, then only queries (current connection, channel,
/// the BSS list's entry for the connected access point).
#[allow(unsafe_code)]
fn wifi(rows: &mut [Row]) {
    if !rows.iter().any(|r| r.wireless && r.link.up) {
        return;
    }
    let mut version = 0u32;
    let mut h = HANDLE::default();
    // SAFETY: outputs are locals; the handle is closed at the end.
    if unsafe { WlanOpenHandle(2, None, &mut version, &mut h) } != 0 {
        return;
    }
    let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
    // SAFETY: the API allocates the list; freed with WlanFreeMemory.
    if unsafe { WlanEnumInterfaces(h, None, &mut list) } == 0 && !list.is_null() {
        // SAFETY: dwNumberOfItems entries follow, as documented.
        let ifs = unsafe {
            std::slice::from_raw_parts(
                (*list).InterfaceInfo.as_ptr(),
                (*list).dwNumberOfItems as usize,
            )
        };
        for i in ifs {
            if i.isState != wlan_interface_state_connected {
                continue;
            }
            let Some(row) = rows.iter_mut().find(|r| r.guid == i.InterfaceGuid) else {
                continue;
            };
            let mut size = 0u32;
            let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
            // SAFETY: a query; the API allocates `data`, freed below.
            if unsafe {
                WlanQueryInterface(
                    h,
                    &i.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    None,
                    &mut size,
                    &mut data,
                    None,
                )
            } == 0
                && !data.is_null()
            {
                // SAFETY: this opcode returns a WLAN_CONNECTION_ATTRIBUTES.
                let c = unsafe { &*(data as *const WLAN_CONNECTION_ATTRIBUTES) };
                let a = &c.wlanAssociationAttributes;
                row.link.signal = Some(a.wlanSignalQuality.min(100) as u8);
                row.link.mbps = Some(u64::from(a.ulRxRate) / 1000);
                let tx = u64::from(a.ulTxRate) / 1000;
                if Some(tx) != row.link.mbps {
                    row.link.tx_mbps = Some(tx);
                }
                row.link.standard = wifi_standard(a.dot11PhyType.0).map(String::from);
                let bssid = a.dot11Bssid;
                // The access point's frequency, for the band.
                let mut bss: *mut WLAN_BSS_LIST = std::ptr::null_mut();
                // SAFETY: a query for the cached scan results; freed below.
                if unsafe {
                    WlanGetNetworkBssList(
                        h,
                        &i.InterfaceGuid,
                        Some(&c.wlanAssociationAttributes.dot11Ssid),
                        dot11_BSS_type_any,
                        false,
                        None,
                        &mut bss,
                    )
                } == 0
                    && !bss.is_null()
                {
                    // SAFETY: dwNumberOfItems entries follow.
                    let entries = unsafe {
                        std::slice::from_raw_parts(
                            (*bss).wlanBssEntries.as_ptr(),
                            (*bss).dwNumberOfItems as usize,
                        )
                    };
                    if let Some(e) = entries.iter().find(|e| e.dot11Bssid == bssid) {
                        row.link.band = band(e.ulChCenterFrequency);
                    }
                    // SAFETY: memory the WLAN API allocated, freed once.
                    unsafe { WlanFreeMemory(bss as *const _) };
                }
                // SAFETY: as above.
                unsafe { WlanFreeMemory(data as *const _) };
            }
            let mut size = 0u32;
            let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
            // SAFETY: a query returning a ULONG channel number.
            if unsafe {
                WlanQueryInterface(
                    h,
                    &i.InterfaceGuid,
                    wlan_intf_opcode_channel_number,
                    None,
                    &mut size,
                    &mut data,
                    None,
                )
            } == 0
                && !data.is_null()
            {
                // SAFETY: this opcode returns one u32.
                row.link.channel = Some(unsafe { *(data as *const u32) });
                // SAFETY: memory the WLAN API allocated, freed once.
                unsafe { WlanFreeMemory(data as *const _) };
            }
        }
        // SAFETY: memory the WLAN API allocated, freed once.
        unsafe { WlanFreeMemory(list as *const _) };
    }
    // SAFETY: the handle WlanOpenHandle gave us.
    unsafe {
        WlanCloseHandle(h, None);
    }
}

/// Letters and digits, lower case: "Intel(R) Wi-Fi 6E AX211 #2" and the
/// device's own description compare equal.
fn key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Attach each interface's link to its network adapter.
pub fn attach(devices: &mut [Device]) {
    let mut rows = rows();
    if rows.is_empty() {
        return;
    }
    wifi(&mut rows);
    let duplex = if rows.iter().any(|r| !r.wireless && r.link.up) {
        duplex_by_guid()
    } else {
        Default::default()
    };
    for d in devices.iter_mut().filter(|d| d.kind == Kind::Network) {
        // The adapter's parts as Windows names them; IP Helper's
        // description is the same text.
        let names: Vec<String> = d
            .instance_ids
            .iter()
            .filter_map(|id| cm::locate(id))
            .flat_map(|n| {
                [cm::FRIENDLY_NAME, cm::DEVICE_DESC]
                    .iter()
                    .filter_map(|k| cm::prop(n, k).and_then(cm::Val::str))
                    .collect::<Vec<_>>()
            })
            .chain(Some(d.name.clone()))
            .map(|s| key(&s))
            .collect();
        if let Some(i) = rows
            .iter()
            .position(|r| names.contains(&key(&r.description)))
        {
            let mut r = rows.remove(i);
            if !r.wireless && r.link.up {
                r.link.full_duplex = duplex
                    .get(&format!("{{{:?}}}", r.guid).to_uppercase())
                    .copied();
            }
            d.link = Some(r.link);
        }
    }
}

#[cfg(test)]
mod tests {
    /// This computer's adapters: `cargo test -p plugged-probe net -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads this computer"]
    fn this_computer() {
        println!("wmi: {:?}", super::duplex_by_guid());
        for r in super::rows() {
            println!(
                "row: {} {:?} {:?}",
                r.description,
                format!("{{{:?}}}", r.guid).to_uppercase(),
                r.link.mbps
            );
        }
    }
}
