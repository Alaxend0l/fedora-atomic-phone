# Building `libbinder.so` with the 0016 fix — no LineageOS checkout, no soong

Goal: rebuild `frameworks/native/libs/binder` (with patches 0015+0016 applied
in `~/Develop/a13-frameworks-native`, branch `lineage-20.0`) for
`aarch64-linux-android33` using only the Android NDK r27 cross toolchain, so
the fix can be dropped into the Waydroid system overlay and A/B tested without
a ~100 GB `repo sync` of the full LineageOS tree.

`build-libbinder.sh` is the working recipe (run it from `/tmp/opencode`, it
expects the sibling source dirs below). Final artifact (0016 applied, all shims in):

    sha256 c9deacd1747dc7d095cbaa4faa6bbffcaafdf3b7c8f7f2e5d60457e22d61960f
    size   1369456 B, SONAME libbinder.so
    NEEDED libstdc++ libutils libcutils liblog libm libdl libc (A13 versions)

## Source inputs (host side)

| what | where | source |
|---|---|---|
| libbinder + `libbinder.map` | `~/Develop/a13-frameworks-native` | `LineageOS/android_frameworks_native@lineage-20.0` (shallow), 0015+0016 applied |
| `libutils`/`libcutils`/`libprocessgroup`/`libsystem` headers | `~/Develop/a13-system-core` | `LineageOS/android_system_core@lineage-20.0` (on A13 `libutils` lives in system/core, **not** frameworks/native) |
| `libbase` | `/tmp/opencode/libbase-src` | googlesource `system/libbase` `android13-release` tarball (`+archive/refs/heads/android13-release.tar.gz`); drop `utf8.cpp` (Windows variant) and `system.cpp` (absent on this branch) |
| `liblog` | `/tmp/opencode/liblog-src` | googlesource `system/logging` `android13-release` tarball (NDK lacks platform `log/log.h`) |
| `fmt` | `/tmp/opencode/fmt-src` | `fmtlib/fmt 8.1.1` (googlesource `external/fmt` has no `android13-release` branch; 404) |
| link stubs | `/tmp/opencode/stubs` | real A13 `libutils.so`/`libcutils.so`/`liblog.so`/`libstdc++.so` pulled from `/var/lib/waydroid/rootfs/system/lib64/` so DT_NEEDED versions match the device |

AIDL codegen: Android SDK `build-tools/35.0.0/aidl --lang=cpp` on the 5
`libs/binder/aidl/android/os/*.aidl` → `gen/`. (Building A13's own aidl from
source stalls on flex/bison/libbase host issues; SDK 35 output is usable with
the two shims below.)

## Shims in `shims/` (all needed, each for a specific A13-vs-toolchain gap)

- `uapi_binder.h` — A13 `binder_module.h` guards (`#ifndef BINDER_FREEZE`)
  break against the NDK r27 kernel uapi `linux/android/binder.h` (newer
  structs + `BINDER_FREEZE` as an enum → redefinition errors). Pin the A13-era
  bionic-generated header and put `-I uapi-include` first.
- `config_site` — NDK libc++ shadow: `_LIBCPP_ABI_NAMESPACE __1` (platform
  libc++ mangles `std::__1`, NDK mangles `std::__ndk1` → 100s of undefined
  `__ndk1` refs) and `_LIBCPP_HARDENING_MODE_DEFAULT` untouched from the
  r27 file except this namespace line.
- `verbose_abort_shim.cpp` — **two A14-isms of libc++18**:
  1. A13's platform libc++ (LLVM 14) predates `std::__1::__libcpp_verbose_abort`,
     which NDK r27 libc++ (LLVM 18) calls for `-fno-exceptions` fatal paths;
     `linker64` failed `CANNOT LINK EXECUTABLE "/system/bin/apexd": cannot
     locate symbol ... referenced by "/system/lib64/libbinder.so"` and init
     exited 1 within ~1 s. Define it as `abort()` (A13-era behaviour). The
     declaration must come from libc++'s own `<__verbose_abort>` (via
     `<fstream>`) — hand-declaring `void __libcpp_verbose_abort(...)` before
     the includes breaks on the `noreturn` attribute / inline-namespace
     mismatch.
  2. libc++18 marks the `char` stream template instantiations
     (`basic_filebuf<char>`, `basic_{i,o,io}fstream`, `basic_stringbuf`,
     `basic_{i,o,io}stringstream`, `basic_istream/ostream<char>`) as `extern
     template` and emits undefined references; A13's `libstdc++.so` never
     exported them. The device's libbinder carries its own instantiations
     (`global: *` map), so the shim adds explicit `template class ...;`
     definitions — the second `CANNOT LINK` hit was
     `cannot locate symbol "_ZNSt3__113basic_filebufIcNS_11char_traitsIcEEEC1Ev"`.
- `shim-utf8.cpp` — A13's `system/libbase` `android13-release` branch ships
  only the **Windows** variant of `utf8.cpp` (`#include <windows.h>`), yet
  `libbinder_ndk.so` imports `utf16_to_utf8`, `utf8_to_utf16`,
  `utf16_to_utf8_length`, `utf8_to_utf16_length` (the device's libbinder
  exports them via `global: *`); the POSIX implementations are rewritten
  here (global namespace, **not** `android::base::` — A13's `utf8.h` only
  declares the Windows `WideToUTF8` prototypes). Without them `vold`
  (`libbinder_ndk` → `libbinder`) fails `VoldNativeService::start()`.
- `Delegate.h` — SDK-35 aidl emits `#include <binder/Delegate.h>` (A14
  header) but the generated A13-interface code never uses it; empty shim.
  Its `delegate(callback)` calls were rewritten to A13-native
  `sp<TDelegator>::make(callback)` in `gen/android/os/BnServiceManager.h`.
- `backtrace_constants.h` — A13 `system/core/libbacktrace` isn't on the
  android13-release branch (404); `utils/CallStack.h` only needs the include
  plus `BACKTRACE_CURRENT_PROCESS/THREAD`.
- `vm.h` — one `frameworks/base` header (`core/jni/include_vm/
  android_runtime/vm.h`) fetched raw; beware: the older googlesource
  `?format=TEXT` URL form 404s and saved the *body* "404: Not Found" —
  verify `http=200`.

## Flags that matter

`-target aarch64-linux-android33 -fPIC -std=c++17 -fno-rtti -fno-exceptions
-femulated-tls` (emulated TLS reproduces the device export
`__emutls_get_address@LIBBINDER`), `-DANDROID_BASE_UNIQUE_FD_DISABLE_IMPLICIT_CONVERSION
-DANDROID_UTILS_REF_BASE_DISABLE_IMPLICIT_CONSTRUCTION` **only for the
libbinder/AIDL TUs** (libbase's own `fchown(unique_fd)` needs the implicit
conversion), link with `-nostdlib++`, real `libstdc++.so` stub and
`-Wl,--version-script=libbinder.map -Wl,-soname,libbinder.so`; no `-lpthread`
(bionic folds it into libc).

## Deploy + observe

Copy over the Waydroid system **overlay upperdir** (no image flash):
`/var/lib/waydroid/overlay_rw/system/system/lib64/libbinder.so` — note the
doubled `system/`: the upperdir *is* the merged rootfs upper, so paths mirror
the container root. Remove the old whiteout (`.wh.libbinder.so`) if testing
the base again. The upperdir change only takes effect on a fresh mount:
`systemctl restart waydroid-container` (as root) then `waydroid session start`
(as `phone`, `WAYLAND_DISPLAY=wayland-1`). `lxc-attach` needs
`-P /var/lib/waydroid/lxc` and **`lxc-unfreeze` first** — attaching to the
FROZEN idle container hangs until timeout.

Gate: `dumpsys media.camera | grep 'Number of camera devices'` (expect 3,
was 0) plus the 0215 v2 kernel trace showing `BR_REPLY data_size 102` in the
`associateClass` window.

## Diagnostic notes (what each failure looks like)

- Container STOPPED 1 s after `lxc-start` with no console output → init exit
  1 from `CANNOT LINK EXECUTABLE`: `console.path=none` swallows it; capture
  with `strace -f -e trace=write -s 300 lxc-start -F ...` and grep
  `write(2, "CANNOT LINK`. `lxc.console.path = pty` is **not** supported by
  the phone's lxc version (`Failed to open proxy terminal "pty"`).
- `Script exited with status 126` in `waydroid.log` is only the
  `lxc.hook.post-stop = /dev/null` noise, not the boot failure itself.
- **`vold: Failed to opendir: No such file or directory` → `reboot,vold-failed`
  is an lxc-env gap, not a libbinder bug**: A13 `vold` `main()` does
  `mkdir("/dev/block/vold")` (`system/vold/main.cpp:89`) but A13 init
  first-stage only makes `/dev/pts`, `/dev/socket`, `/dev/dm-user` on its own
  `/dev` tmpfs (`system/core/init/first_stage_init.cpp:236-239`) — on real
  hardware `/dev/block` comes from the kernel devtmpfs. With `lxc.autodev = 0`
  the container `/dev` lacks `block`, the `mkdir` fails ENOENT and
  `reboot_on_failure` kills the boot (intermittently, depending on mount
  ordering). Fix: `lxc.mount.entry = none dev/block tmpfs nosuid,mode=0755,create=dir 0 0`
  in `config_nodes` (backed up as `config_nodes.0216.bak`).
- Once past `opendir`, `vold: Unable to start VoldNativeService` (silent, no
  `ServiceManager addService failure` log — A13 `BinderService::publish()`
  has no error log) can still come from the rust kernel driver racing SELinux
  init: `dmesg` shows `binder: Failed to get security ctx for id 0:
  EOPNOTSUPP` + `transaction call to <sm>:0 failed EOPNOTSUPP, code 2
  size 88-0` (`code 2` = `IServiceManager::addService`) on the failing
  boots, absent on successful ones — same for base and patched libbinder, so
  treat it as a boot race, not a 0016 regression; retry `waydroid session
  start`.
- Symbol-set audit: compare `llvm-readelf -s -W` export/import lists against
  `stubs/libbinder-device.so` with version suffixes stripped (`sub(/@.*/,
  "")`) — the residual 112 "missing exports" are pure `std::__1` libc++
  template internals, no libbinder class symbol is lost; the A13 `libbinder.map`
  is just `global: *`.
