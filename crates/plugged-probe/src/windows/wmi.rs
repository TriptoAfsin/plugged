// SPDX-License-Identifier: AGPL-3.0-or-later

//! Read-only WMI queries (`SELECT` in WQL), for what Windows only reports
//! there: network adapters' duplex (MSFT_NetAdapter) and drives' health
//! (MSFT_PhysicalDisk). WMI's methods and writes are never used.

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, HSTRING};

/// One property's value, as far as Plugged needs to tell them apart.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Str(String),
    Int(i64),
    Bool(bool),
    Null,
}

impl Val {
    pub fn str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn int(&self) -> Option<i64> {
        match self {
            Val::Int(n) => Some(*n),
            _ => None,
        }
    }
    pub fn bool(&self) -> Option<bool> {
        match self {
            Val::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

fn val(v: &VARIANT) -> Val {
    if let Ok(b) = bool::try_from(v)
        && v.vt().0 == 11
    {
        return Val::Bool(b);
    }
    if let Ok(n) = i64::try_from(v) {
        return Val::Int(n);
    }
    if let Ok(s) = BSTR::try_from(v) {
        return Val::Str(s.to_string());
    }
    Val::Null
}

/// `SELECT <props> FROM ...` in `namespace` ("ROOT\\StandardCimv2"): one row
/// per object, values in the order of `props`. Empty when WMI refuses or
/// the class doesn't exist. Blocks: call it off the UI thread.
#[allow(unsafe_code)]
pub fn query(namespace: &str, wql: &str, props: &[&str]) -> Vec<Vec<Val>> {
    let mut out = Vec::new();
    // SAFETY: COM for this (background) thread; an earlier initialisation in
    // another mode just returns an error we can ignore.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut run = || -> windows::core::Result<()> {
        // SAFETY: creating WMI's locator object, a documented COM class.
        let locator: IWbemLocator =
            unsafe { CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)? };
        // SAFETY: connecting to a local namespace; all arguments are owned.
        let services = unsafe {
            locator.ConnectServer(
                &BSTR::from(namespace),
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
                &BSTR::from(wql),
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
            let mut vals = Vec::with_capacity(props.len());
            for p in props {
                let name = HSTRING::from(*p);
                let mut v = VARIANT::default();
                // SAFETY: reading one property into an owned VARIANT.
                let ok = unsafe { obj.Get(&name, 0, &mut v, None, None) }.is_ok();
                vals.push(if ok { val(&v) } else { Val::Null });
            }
            out.push(vals);
        }
        Ok(())
    };
    let _ = run();
    out
}
