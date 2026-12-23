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
//! to register and `listServices` for A13
//! `CameraProviderManager::init()` to enumerate the
//! `ICameraProvider` instances (0->3). Replies carry the
//! service's binder handle; `getService`'s blocking wait is
//! the MVP's one deliberate simplification (return the null
//! handle 0 instead - the container retries in its own loop).

use std::collections::HashMap;

use binder_core::aidl;
use binder_core::{Parcel, ParcelReader};

/// Registry mapping service name -> the addService sender's
/// handle index in THIS binder domain. `checkService` echoes
/// it as `TYPE_HANDLE <n>` (0213: the driver already
/// re-keyed the provider's `TYPE_BINDER` to that handle when
/// delivering `addService`, so the index is a valid node
/// reference in this domain; the earlier `TYPE_BINDER`
/// re-key via an out-of-band cookie side-channel hit the
/// `get_existing_node` cookie-mismatch `EINVAL`).
#[derive(Default)]
pub struct ServiceRegistry {
    services: HashMap<String, u64>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Decode one request and produce the reply Parcel, or an
    /// `Error` the caller maps to a binder-level failure
    /// (`BR_FAILED_REPLY` / an `EX_*` exception).
    pub fn dispatch(&mut self, code: u32, req: &[u8]) -> Result<Parcel, Error> {
        // Raw `IBinder` codes carry no interface token - they
        // must bypass the AIDL token check or the serve loop
        // answers `BR_FAILED_REPLY` and libbinder marks the
        // node dead (0213: `_PNG` seen from the container,
        // 0158 step 3).
        match code {
            aidl::PING_TRANSACTION | aidl::SYSPROPS_TRANSACTION => {
                return Ok(empty_success());
            }
            aidl::INTERFACE_TRANSACTION => {
                // BpBinder::getInterfaceDescriptor() reads a
                // BARE string16 - no EX_NONE header (A14
                // BpBinder.cpp:267-289). A13's code is
                // B_PACK_CHARS('_','N','T','F') (0213).
                let mut rep = Parcel::new();
                rep.write_string16(Some(aidl::SERVICE_MANAGER_DESCRIPTOR));
                return Ok(rep);
            }
            aidl::DUMP_TRANSACTION | aidl::SHELL_COMMAND_TRANSACTION => {
                // AOSP `BBinder::dump` replies with an fd;
                // -1 means "no stream to copy" and the
                // client skips it.
                let mut rep = Parcel::new();
                rep.write_int32(-1); // fd
                return Ok(rep);
            }
            _ => {}
        }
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
                // The driver rewrote the caller's TYPE_BINDER
                // into TYPE_HANDLE in THIS domain; store that
                // index and echo it from `checkService`
                // (`write_binder`) - the node already exists
                // here, so no out-of-band cookie side-channel
                // is needed (0213: the `sm13` C probe showed
                // a plain `TYPE_HANDLE` reply passes the
                // 7.4-rc3 driver, while the `TYPE_BINDER`
                // re-key guess hit the silent
                // `get_existing_node` cookie-mismatch
                // `EINVAL`, process.rs:294).
                let handle = r.read_binder().ok_or(Error::BadArg)?;
                // skip: tryLock (int32), allowIsolated (int32)
                r.skip(4).ok_or(Error::BadArg)?;
                r.skip(4).ok_or(Error::BadArg)?;
                self.services.insert(name.clone(), handle as u64);
                eprintln!("registered {name} handle {handle}");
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
                    Some(handle) => {
                        // The provider's `addService` object
                        // was re-keyed to a `TYPE_HANDLE` in
                        // THIS domain (handle 0 node lives
                        // here); echo that same handle back
                        // (0213: the container's
                        // `service check ... -> found` gate
                        // passes with this reply; the
                        // `ATLH_SM_REPLY_MODE` bisect env is
                        // retired).
                        eprintln!("checkService {name} -> TYPE_HANDLE {handle}");
                        rep.write_binder(*handle as u32);
                    }
                    None => {
                        // getService blocking-wait is the MVP
                        // simplification: answer the null
                        // object and let the caller retry.
                        // AIDL null = `TYPE_HANDLE` with
                        // handle 0 - exactly what A14
                        // `Parcel::flattenBinder(nullptr)`
                        // writes (`handle=0, binder=0,
                        // cookie=0`, 0213-Pinned from
                        // Parcel.cpp:209); the receiver's
                        // `unflattenBinder` maps handle 0 to
                        // a null `sp<IBinder>`. A
                        // `TYPE_BINDER(0, 0)` instead names
                        // this domain's context-manager node
                        // (ptr=cookie=0 from
                        // `BINDER_SET_CONTEXT_MGR`) and the
                        // driver hands back a non-null
                        // handle-0 reference (0213).
                        eprintln!("checkService {name} -> null");
                        rep.write_binder(0);
                    }
                }
                Ok(rep)
            }
            aidl::SM_LIST_SERVICES => {
                // A13 CameraProviderManager::init() enumerates
                // the `ICameraProvider` instances through
                // listServices(dumpPriority); answering
                // Unsupported here was the next 0->3 blocker
                // after 0217 closed the secid-0 EOPNOTSUPP
                // (checkService already returns TYPE_HANDLE 1).
                // The dumpPriority argument is ignored: the
                // host SM has no priority-scoped views.
                r.read_int32().ok_or(Error::BadArg)?;
                let mut names: Vec<&str> = self.services.keys().map(String::as_str).collect();
                names.sort();
                eprintln!("listServices -> {names:?}");
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_string_list(&names);
                Ok(rep)
            }
            aidl::SM_GET_DECLARED_INSTANCES => {
                // A13 CameraProviderManager::init enumerates
                // provider instances with
                // getDeclaredInstances(iface)
                // (libcameraservice
                // CameraProviderManager.cpp:137), NOT
                // listServices - answering Unsupported here
                // was the silent 0->3 blocker after 0217 +
                // checkService TYPE_HANDLE 1. Reply with the
                // registered suffixes: stored names are full
                // `iface/instance`, so strip the interface
                // prefix and return the `instance` parts
                // (internal/0 -> "0" style is AIDL's
                // `getDeclaredInstances` contract).
                let iface = r
                    .read_string16()
                    .ok_or(Error::BadArg)?
                    .ok_or(Error::BadArg)?;
                let prefix = format!("{iface}/");
                let mut instances: Vec<&str> = self
                    .services
                    .keys()
                    .filter_map(|n| n.strip_prefix(&prefix))
                    .collect();
                instances.sort();
                eprintln!("getDeclaredInstances {iface} -> {instances:?}");
                let mut rep = Parcel::new();
                rep.write_exception(aidl::STATUS_NONE);
                rep.write_string_list(&instances);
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
    use binder_core::BinderObject;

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
    fn add_then_check_returns_node() {
        let mut reg = ServiceRegistry::new();
        let (code, req) = add_req(aidl::CAMERA_PROVIDER_DESCRIPTOR, 4);
        reg.dispatch(code, &req).expect("add ok");
        let (code, req) = check_req(aidl::CAMERA_PROVIDER_DESCRIPTOR);
        let rep = reg.dispatch(code, &req).expect("check ok");
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        // The node comes back as the same `TYPE_HANDLE` index
        // the driver gave the registering daemon in this
        // domain (0213: the `sm13` C probe showed a plain
        // `TYPE_HANDLE` reply passes the 7.4-rc3 driver,
        // while a `TYPE_BINDER` re-key guess hits the silent
        // `get_existing_node` cookie-mismatch `EINVAL`).
        assert_eq!(r.read_binder_object(), Some(BinderObject::Handle(4)));
    }

    #[test]
    fn list_services_returns_registered_names() {
        // A13 CameraProviderManager::init() needs the
        // `ICameraProvider/internal/0` instance name back from
        // listServices (SM_LIST_SERVICES=4), not Unsupported.
        let mut reg = ServiceRegistry::new();
        let (code, req) = add_req(aidl::CAMERA_PROVIDER_DESCRIPTOR, 1);
        reg.dispatch(code, &req).expect("add ok");
        let mut p = Parcel::new();
        p.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        p.write_int32(0); // dumpPriority
        let rep = reg
            .dispatch(aidl::SM_LIST_SERVICES, p.data())
            .expect("list ok");
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_int32(), Some(1));
        assert_eq!(
            r.read_string16(),
            Some(Some(aidl::CAMERA_PROVIDER_DESCRIPTOR.to_string()))
        );
    }

    #[test]
    fn check_unknown_returns_null_handle() {
        let mut reg = ServiceRegistry::new();
        let (code, req) = check_req("nope");
        let rep = reg.dispatch(code, &req).unwrap();
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        // AIDL null = `TYPE_HANDLE` with handle 0 - exactly
        // what A14 `Parcel::flattenBinder(nullptr)` writes
        // (`handle=0, binder=0, cookie=0`, 0213-Pinned from
        // Parcel.cpp:209); the receiver maps handle 0 to a
        // null `sp<IBinder>`.
        assert_eq!(r.read_binder_object(), Some(BinderObject::Handle(0)));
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
    fn raw_ibinder_codes_bypass_token() {
        // 0213: `_PNG`/`_INT` carry no interface token; an
        // error reply here makes libbinder treat the sm node
        // as dead (0158 step 3).
        let mut reg = ServiceRegistry::new();
        let rep = reg.dispatch(aidl::PING_TRANSACTION, &[]).unwrap();
        assert!(ParcelReader::new(rep.data()).read_exception().is_some());

        let rep = reg.dispatch(aidl::INTERFACE_TRANSACTION, &[]).unwrap();
        assert_eq!(
            ParcelReader::new(rep.data()).read_string16(),
            Some(Some(aidl::SERVICE_MANAGER_DESCRIPTOR.into()))
        );

        let rep = reg.dispatch(aidl::DUMP_TRANSACTION, &[]).unwrap();
        assert_eq!(ParcelReader::new(rep.data()).read_int32(), Some(-1));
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
    fn get_declared_instances_returns_suffixes() {
        // The 0->3 enumeration call: A13 asks
        // getDeclaredInstances("...ICameraProvider") and
        // expects the registered instance suffix back.
        let mut reg = ServiceRegistry::new();
        let (code, req) = add_req(&format!("{}/internal/0", aidl::CAMERA_PROVIDER_DESCRIPTOR), 1);
        reg.dispatch(code, &req).expect("add ok");
        let mut p = Parcel::new();
        p.write_interface_token(aidl::SERVICE_MANAGER_DESCRIPTOR);
        p.write_string16(Some(aidl::CAMERA_PROVIDER_DESCRIPTOR));
        let rep = reg
            .dispatch(aidl::SM_GET_DECLARED_INSTANCES, p.data())
            .expect("getDeclaredInstances ok");
        let mut r = ParcelReader::new(rep.data());
        assert_eq!(r.read_exception(), Some(aidl::STATUS_NONE));
        assert_eq!(r.read_int32(), Some(1));
        assert_eq!(r.read_string16(), Some(Some("internal/0".into())));
    }

    #[test]
    fn unsupported_code() {
        let mut reg = ServiceRegistry::new();
        let (_, req) = check_req("x");
        assert_eq!(
            reg.dispatch(aidl::SM_REGISTER_FOR_NOTIFICATIONS, &req)
                .err(),
            Some(Error::Unsupported(aidl::SM_REGISTER_FOR_NOTIFICATIONS))
        );
    }
}
