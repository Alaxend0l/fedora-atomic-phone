/*
 * Minimal stand-in for libbacktrace's backtrace_constants.h (A13),
 * needed only to satisfy utils/CallStack.h includes during the
 * no-soong libbinder cross build. Values match
 * system/core/libbacktrace's public constants.
 */
#ifndef _BACKTRACE_BACKTRACE_CONSTANTS_H
#define _BACKTRACE_BACKTRACE_CONSTANTS_H

#define BACKTRACE_CURRENT_PROCESS (-2)
#define BACKTRACE_CURRENT_THREAD (-1)

namespace android {
namespace backtrace {

enum {
    BACKTRACE_TAG_NONE = 0,
    BACKTRACE_TAG_LOG = 1 << 0,
    BACKTRACE_TAG_DEBUGGERD = 1 << 1,
};

}  // namespace backtrace
}  // namespace android

#endif  // _BACKTRACE_BACKTRACE_CONSTANTS_H
