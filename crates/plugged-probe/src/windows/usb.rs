// SPDX-License-Identifier: AGPL-3.0-or-later

//! USB ports and link speeds from the hub driver, the way Microsoft's USBView
//! reads them. Only the hub "get information" IOCTLs (usbioctl.h), which
//! return what the hub driver already knows: no request is sent to any
//! device, and no port is reset or re-enumerated.

use super::cm::{self, INSTANCE_ID};
use windows::Win32::Foundation::{CloseHandle, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::core::{GUID, PCWSTR};

/// GUID_DEVINTERFACE_USB_HUB.
const HUB_INTERFACE: GUID = GUID::from_u128(0xf18a0e88_c30c_11d0_8815_00a0c906bed8);

/// CTL_CODE(FILE_DEVICE_USB, function, METHOD_BUFFERED, FILE_ANY_ACCESS).
const fn usb_ioctl(function: u32) -> u32 {
    (0x22 << 16) | (function << 2)
}
const GET_NODE_INFORMATION: u32 = usb_ioctl(258);
const GET_NODE_CONNECTION_DRIVERKEY_NAME: u32 = usb_ioctl(264);
const GET_NODE_CONNECTION_INFORMATION_EX: u32 = usb_ioctl(274);
const GET_HUB_INFORMATION_EX: u32 = usb_ioctl(277);
const GET_PORT_CONNECTOR_PROPERTIES: u32 = usb_ioctl(278);
const GET_NODE_CONNECTION_INFORMATION_EX_V2: u32 = usb_ioctl(279);

/// USB_HUB_TYPE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubType {
    Root,
    Usb2,
    Usb3,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Connection {
    /// USB_DEVICE_SPEED: 0 low, 1 full, 2 high, 3 super.
    pub speed: u8,
    /// USB_NODE_CONNECTION_INFORMATION_EX_V2_FLAGS.
    pub flags: u32,
    pub vendor_id: u16,
    pub product_id: u16,
    pub is_hub: bool,
    /// The attached device's driver key, matching its DEVPKEY_Device_Driver.
    pub driver_key: Option<String>,
    /// Interrupt IN endpoint intervals (bInterval) of the open pipes.
    pub interrupt_in: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct HubPort {
    pub index: u32,
    pub user_connectable: bool,
    pub type_c: bool,
    /// USB_PROTOCOLS the port supports: 1 = 1.1, 2 = 2.0, 4 = 3.x.
    pub protocols: u32,
    pub companion: bool,
    pub connection: Option<Connection>,
}

#[derive(Clone, Debug)]
pub struct Hub {
    pub instance_id: String,
    pub kind: HubType,
    pub ports: Vec<HubPort>,
}

struct Handle(HANDLE);
impl Drop for Handle {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: closing a handle this module opened.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Open a hub for its information IOCTLs. USBView opens hubs with
/// GENERIC_WRITE because the hub driver requires an access right on the
/// handle; the IOCTLs used here are all FILE_ANY_ACCESS "get" calls, and
/// nothing is ever written through the handle.
#[allow(unsafe_code)]
fn open(path: &str) -> Option<Handle> {
    let w = cm::wide(path);
    for access in [0u32, GENERIC_WRITE.0] {
        // SAFETY: `w` is NUL-terminated; no security attributes or template.
        let h = unsafe {
            CreateFileW(
                PCWSTR(w.as_ptr()),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        };
        if let Ok(h) = h {
            let h = Handle(h);
            if ioctl(&h, GET_NODE_INFORMATION, &mut [0u8; 80]).is_some() {
                return Some(h);
            }
        }
    }
    None
}

/// One buffered IOCTL: `buf` is both input and output. Returns the bytes
/// written back.
#[allow(unsafe_code)]
fn ioctl(h: &Handle, code: u32, buf: &mut [u8]) -> Option<usize> {
    let mut got = 0u32;
    let len = buf.len() as u32;
    let p = buf.as_mut_ptr().cast();
    // SAFETY: input and output are the same live buffer of `len` bytes.
    unsafe { DeviceIoControl(h.0, code, Some(p), len, Some(p), len, Some(&mut got), None) }
        .ok()
        .map(|()| got as usize)
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn port_count(h: &Handle) -> (HubType, u32) {
    // USB_HUB_INFORMATION_EX: HubType (ULONG), HighestPortNumber (USHORT), ...
    let mut b = [0u8; 128];
    if ioctl(h, GET_HUB_INFORMATION_EX, &mut b).is_some() {
        let kind = match u32_at(&b, 0) {
            1 => HubType::Root,
            2 => HubType::Usb2,
            3 => HubType::Usb3,
            _ => HubType::Unknown,
        };
        return (kind, u32::from(u16_at(&b, 4)));
    }
    // USB_NODE_INFORMATION: NodeType (ULONG), then the hub descriptor whose
    // third byte is bNumberOfPorts.
    let mut b = [0u8; 80];
    if ioctl(h, GET_NODE_INFORMATION, &mut b).is_some() {
        return (HubType::Unknown, u32::from(b[6]));
    }
    (HubType::Unknown, 0)
}

fn connection(h: &Handle, index: u32) -> Option<Connection> {
    // USB_NODE_CONNECTION_INFORMATION_EX (packed): ConnectionIndex @0,
    // DeviceDescriptor @4 (18 bytes: idVendor @12, idProduct @14),
    // CurrentConfigurationValue @22, Speed @23, DeviceIsHub @24,
    // DeviceAddress @25, NumberOfOpenPipes @27, ConnectionStatus @31,
    // PipeList @35 (USB_PIPE_INFO: 7-byte endpoint descriptor + ULONG).
    let mut b = vec![0u8; 35 + 32 * 11];
    b[..4].copy_from_slice(&index.to_le_bytes());
    ioctl(h, GET_NODE_CONNECTION_INFORMATION_EX, &mut b)?;
    if u32_at(&b, 31) != 1 {
        return None; // not DeviceConnected
    }
    let pipes = (u32_at(&b, 27) as usize).min(32);
    let interrupt_in = (0..pipes)
        .map(|i| &b[35 + i * 11..35 + i * 11 + 7])
        .filter(|ep| ep[3] & 0x03 == 0x03 && ep[2] & 0x80 != 0)
        .map(|ep| ep[6])
        .collect();

    // USB_NODE_CONNECTION_INFORMATION_EX_V2: ConnectionIndex, Length,
    // SupportedUsbProtocols (in: what we understand), Flags (out).
    let mut v2 = [0u8; 16];
    v2[..4].copy_from_slice(&index.to_le_bytes());
    v2[4..8].copy_from_slice(&16u32.to_le_bytes());
    v2[8..12].copy_from_slice(&7u32.to_le_bytes());
    let flags = ioctl(h, GET_NODE_CONNECTION_INFORMATION_EX_V2, &mut v2)
        .map(|_| u32_at(&v2, 12))
        .unwrap_or(0);

    // USB_NODE_CONNECTION_DRIVERKEY_NAME: ConnectionIndex, ActualLength,
    // DriverKeyName (WCHAR[]).
    let mut k = vec![0u8; 8 + 2 * 512];
    k[..4].copy_from_slice(&index.to_le_bytes());
    let driver_key = ioctl(h, GET_NODE_CONNECTION_DRIVERKEY_NAME, &mut k).map(|_| {
        let words: Vec<u16> = k[8..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let end = words.iter().position(|&c| c == 0).unwrap_or(words.len());
        String::from_utf16_lossy(&words[..end])
    });

    Some(Connection {
        speed: b[23],
        flags,
        vendor_id: u16_at(&b, 12),
        product_id: u16_at(&b, 14),
        is_hub: b[24] != 0,
        driver_key: driver_key.filter(|s| !s.is_empty()),
        interrupt_in,
    })
}

fn port(h: &Handle, index: u32) -> HubPort {
    // USB_PORT_CONNECTOR_PROPERTIES: ConnectionIndex, ActualLength,
    // UsbPortProperties (bits: 1 user-connectable, 8 Type-C),
    // CompanionIndex (USHORT), CompanionPortNumber, CompanionHubSymbolicLinkName.
    let mut c = vec![0u8; 16 + 2 * 256];
    c[..4].copy_from_slice(&index.to_le_bytes());
    let (props, companion) = ioctl(h, GET_PORT_CONNECTOR_PROPERTIES, &mut c)
        .map(|_| (u32_at(&c, 8), u16_at(&c, 14) != 0))
        .unwrap_or((1, false));
    let mut v2 = [0u8; 16];
    v2[..4].copy_from_slice(&index.to_le_bytes());
    v2[4..8].copy_from_slice(&16u32.to_le_bytes());
    v2[8..12].copy_from_slice(&7u32.to_le_bytes());
    let protocols = ioctl(h, GET_NODE_CONNECTION_INFORMATION_EX_V2, &mut v2)
        .map(|_| u32_at(&v2, 8))
        .unwrap_or(0);
    HubPort {
        index,
        user_connectable: props & 1 != 0,
        type_c: props & 8 != 0,
        protocols,
        companion,
        connection: connection(h, index),
    }
}

/// Every hub the OS has, with its ports.
pub fn hubs() -> Vec<Hub> {
    cm::interfaces(&HUB_INTERFACE)
        .into_iter()
        .filter_map(|path| {
            let instance_id = cm::interface_prop(&path, &INSTANCE_ID)?.str()?;
            let h = open(&path)?;
            let (kind, n) = port_count(&h);
            let ports = (1..=n.min(127)).map(|i| port(&h, i)).collect();
            Some(Hub {
                instance_id,
                kind,
                ports,
            })
        })
        .collect()
}
