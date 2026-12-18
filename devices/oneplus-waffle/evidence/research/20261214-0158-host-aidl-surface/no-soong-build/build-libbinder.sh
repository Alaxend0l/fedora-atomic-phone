#!/bin/bash
# Minimal no-soong cross build of A13 libbinder.so (0015+0016) for
# oneplus-waffle Waydroid - only frameworks/native + system/core
# (libcutils) + system/libbase + system/logging + external/fmt +
# 5 generated AIDL files + one vm.h header.
set -euo pipefail
NDK=~/Android/Sdk/ndk/27.0.12077973
CXX=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/clang++
TARGET=aarch64-linux-android33
N=${N:-$HOME/Develop/a13-frameworks-native}
C=/tmp/opencode
OUT=${OUT:-$C/libbinder-out}
mkdir -p "$OUT/obj"

INC=(
  -I "$C/libcxx-site"
  -I "$C/uapi-include"
  -I "$N/libs/binder/include"
  -I "$C/gen"
  -I "$C/shim-include"
  -I "$HOME/Develop/a13-system-core/libutils/include"
  -I "$HOME/Develop/a13-system-core/libcutils/include"
  -I "$HOME/Develop/a13-system-core/libprocessgroup/include"
  -I "$C/libbacktrace-include"
  -I "$HOME/Develop/a13-system-core/libsystem/include"
  -I "$C/liblog-src/liblog/include"
  -I "$C/libbase-src/include"
  -I "$C/fmt-src/include"
  -I "$C/vm-include"
)
FLAGS=(-target "$TARGET" -fPIC -std=c++17 -O2 -g0 -fno-rtti -fno-exceptions
  -femulated-tls -DANDROID -DNDEBUG)
BINDER_DEFS=(
  -DANDROID_BASE_UNIQUE_FD_DISABLE_IMPLICIT_CONVERSION
  -DANDROID_UTILS_REF_BASE_DISABLE_IMPLICIT_CONSTRUCTION)

BINDERSRC=(Binder BpBinder BufferedTextOutput Debug FdTrigger IInterface
  IMemory IPCThreadState IResultReceiver IServiceManager IShellCallback
  LazyServiceRegistrar MemoryBase MemoryDealer MemoryHeapBase Parcel
  ParcelableHolder ParcelFileDescriptor PersistableBundle ProcessState
  RpcSession RpcServer RpcState RpcTransportRaw Static Stability Status
  TextOutput Utils IPermissionController PermissionCache PermissionController)
AIDLSRC=(android/os/ConnectionInfo android/os/IClientCallback
  android/os/IServiceCallback android/os/IServiceManager
  android/os/ServiceDebugInfo)
BASESRC=(file strings threads chrono_utils hex parsebool
  posix_strerror_r errors_unix cmsg mapped_file properties process
  logging stringprintf parsenetaddress)
OBJS=
compile() { # src extra-flags...
  local src="$1"; shift
  local o="$OUT/obj/$(echo "$src" | tr '/' '_').o"
  "$CXX" "${FLAGS[@]}" "$@" "${INC[@]}" -c "$src" -o "$o"
  OBJS+=" $o"
}
for f in "${BINDERSRC[@]}"; do compile "$N/libs/binder/$f.cpp" "${BINDER_DEFS[@]}"; done
for f in "${AIDLSRC[@]}"; do compile "$C/gen/$f.cpp" "${BINDER_DEFS[@]}"; done
for f in "${BASESRC[@]}"; do compile "$C/libbase-src/$f.cpp"; done
for f in format os; do compile "$C/fmt-src/src/$f.cc"; done
compile "$C/shim-verbose-abort.cpp"
compile "$C/shim-utf8.cpp"
[[ -f "$C/shim-timing.cpp" ]] && compile "$C/shim-timing.cpp"

"$CXX" "${FLAGS[@]}" -shared -nostdlib++ -Wl,-soname,libbinder.so \
  -Wl,--version-script="$N/libs/binder/libbinder.map" \
  -o "$OUT/libbinder.so" $OBJS \
  "$C/stubs/libstdc++.so" \
  "$C/stubs/libutils.so" "$C/stubs/libcutils.so" "$C/stubs/liblog.so" \
  -lm -ldl
ls -la "$OUT/libbinder.so"
