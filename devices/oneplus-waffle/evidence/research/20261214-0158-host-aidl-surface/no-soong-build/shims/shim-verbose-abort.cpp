// A13's platform libc++ (LLVM 14) predates std::__1::__libcpp_verbose_abort,
// which NDK r27 libc++ (LLVM 18) calls for -fno-exceptions fatal paths.
// Provide the A13-era behaviour: print nothing extra, abort().
// (Declaration comes from <__verbose_abort> via <fstream> so the noreturn
// attribute and inline namespace match libc++'s own header.)
#include <fstream>
#include <sstream>
#include <stdlib.h>

// NDK libc++18 marks these stream template instantiations as extern
// (emitted as undefined references), but A13's libstdc++.so (LLVM 14) never
// exported them. The device's libbinder carries its own instantiations
// (`global: *` map); do the same: force local definitions so linker64 can
// resolve libbinder.so without an A14 libc++.
namespace std {
namespace __1 {
template class basic_filebuf<char>;
template class basic_ifstream<char>;
template class basic_ofstream<char>;
template class basic_fstream<char>;
template class basic_stringbuf<char>;
template class basic_istringstream<char>;
template class basic_ostringstream<char>;
template class basic_stringstream<char>;
template class basic_istream<char>;
template class basic_ostream<char>;

void __libcpp_verbose_abort(const char* format, ...) {
  abort();
}
}  // namespace __1
}  // namespace std
