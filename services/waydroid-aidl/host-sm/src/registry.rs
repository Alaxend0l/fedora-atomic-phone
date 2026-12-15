// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 2: the `BnIServiceManager` half of
//! `waydroid-host-sm` - an in-memory service registry driven
//! by decoded AIDL requests, kept free of `/dev/binder` so it
//! is unit-testable while the host-side handle-0 domain waits
//! on the owner's in-tree-binderfs boot Image (0209).
//!
//! AIDL surface (android.os.IServiceManager, codes pinned as
//! assumptions in `binder-core::aidl` until 0210): the 0015
//! container `queryHostService` path only exercises
//! `checkService`; `addService` is needed for our own daemons
//! to register. Replies carry the service's binder handle;
//! `getService`'s blocking wait is the MVP's one deliberate
//! simplification (return the null handle 0 instead - the
//! container retries in its own loop).

use std::collections::HashMap;

use binder_core::aidl;
use binder_core::{Parcel, ParcelReader};

/// Registry mapping service name -> remote handle (as seen
/// by the querying domain). A real BpServiceManager sends a
/// `flat_binder_object` in the `addService` argument; the
/// driver translates each local object to a per-domain
/// handle, which is what we store.
#[derive(Default)]
pub struct ServiceRegistry {
    services: HashMap<String, u32>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Decode one request and produce the reply Parcel, or an
    /// `Error` the caller maps to a binder-level failure
    /// (`BR_FAILED_REPLY` / an `EX_*` exception).
    pub fn dispatch(&mut self, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        let mut r = ParcelReader::new(req);
        // Every AIDL body starts with the interface token.
        let token = r.read_interface_token();
        if token.as_deref() != Some(aidl::SERVICE_MANAGER_DESCRIPTOR) {
            return Err(Error::BadToken(token.unwrap_or_default()));
        }
        match code {
            aidl::SM_ADD_SERVICE => {
                let name = r
                    .read_string16()
                    .ok_or(Error::BadArg)?
                    .ok_or(Error::BadArg)?;
                let handle = r.read_binder().ok_or(Error::BadArg)?;
                // skip: tryLock (int32), allowIsolated (int32)
                r.skip(4).ok_or(Error::BadArg)?;
                r.skip(4).ok_or(Error::BadArg)?;
                self.services.insert(name, handle);
                Ok(empty_success())
            }
            aidl::SM_GET_SERVICE | aidl::SM_CHECK_SERVICE => {
                let name = r
                    .read_string16()
                    .ok_or(Error::BadArg)?
                    .ok_or(Error::BadArg)?;
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                match self.services.get(&name) {
                    Some(h) => rep.write_binder(*h),
                    None => {
                        // getService blocking-wait is the MVP
                        // simplification: answer the null
                        // handle 0 and let the caller retry.
                        rep.write_binder(0);
                    }
                }
                Ok(rep)
            }
            aidl::SM_IS_DECLARED => {
                let name = r
                    .read_string16()
                    .ok_or(Error::BadArg)?
                    .ok_or(Error::BadArg)?;
                let declared = self.services.contains_key(&name);
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_int32(declared as i32);
                Ok(rep)
            }
            _ => Err(Error::Unsupported(code)),
        }
    }
}

/// A reply that carries only the `STATUS_NONE` exception
/// header (void return).
fn empty_success() -> Parcel {
    let mut rep = Parcel::new();
    rep.write_exception(aidl::STATUS_NONE);
    rep
}

/// Errors the caller maps to binder-level failures.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// interface token mismatch
    BadToken(String),
    /// missing/invalid argument
    BadArg,
    /// unimplemented method code
    Unsupported(u32),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_req(name: &str, handle: u32) -> (u32, Vec<u8>) {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        p.write_string16(Some(name));
        p.write_binder(handle);
        p.write_int32(0); // tryLock
        p.write_int32(0); // allowIsolated
        (aidl::SM_ADD_SERVICE, p.data().to_vec())
    }

    fn check_req(name: &str) -> (u32, Vec<u8>) {
        let mut p = Parcel::new();
        p.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        p.write_string16(Some(name));
        (aidl::SM_CHECK_SERVICE, p.data().to_vec())
    }

    #[test]
    fn add_then_check_returns_handle() {
        let mut reg = ServiceRegistry::new();
        let (code, req) = add_req(aidl::CAMERA_PROVIDER_DESCRIPTOR, 4);
        reg.dispatch(code, &req).expect("add ok");
        let (code, req) = check_req(aidl::CAMERA_PROVIDER_DESCRIPTOR);
        let rep = reg.dispatch(code, &req).expect("check ok");
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_binder(), Some(4));
    }

    #[test]
    fn check_unknown_returns_null_handle() {
        let mut reg = ServiceRegistry::new();
        let (code, req) = check_req("nope");
        let rep = reg.dispatch(code, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_binder(), Some(0));
    }

    #[test]
    fn is_declared_reflects_registry() {
        let mut reg = ServiceRegistry::new();
        let (_, req) = check_req("svc");
        // not yet declared
        let rep = reg.dispatch(aidl::SM_IS_DECLARED, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        r.read_exception().unwrap();
        assert_eq!(r.read_int32(), Some(0));
        // after add
        let (code, areq) = add_req("svc", 9);
        reg.dispatch(code, &areq).unwrap();
        let rep = reg.dispatch(aidl::SM_IS_DECLARED, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        r.read_exception().unwrap();
        assert_eq!(r.read_int32(), Some(1));
    }

    #[test]
    fn bad_token_rejected() {
        let mut reg = ServiceRegistry::new();
        let mut p = Parcel::new();
        p.write_interface_token("bogus");
        assert_eq!(
            reg.dispatch(aidl::SM_CHECK_SERVICE, p.data()).err(),
            Some(Error::BadToken("bogus".into()))
        );
    }

    #[test]
    fn unsupported_code() {
        let mut reg = ServiceRegistry::new();
        let (_, req) = check_req("x");
        assert_eq!(
            reg.dispatch(aidl::SM_GET_INTERFACE_DEBUG, &req).err(),
            Some(Error::Unsupported(aidl::SM_GET_INTERFACE_DEBUG))
        );
    }
}
