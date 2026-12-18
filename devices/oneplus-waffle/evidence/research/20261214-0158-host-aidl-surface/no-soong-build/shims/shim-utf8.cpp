// A13's system/libbase android13-release branch only ships the Windows
// variant of utf8.cpp; the POSIX implementations of the four conversion
// helpers (exported by the device's libbinder via `global: *`) are written
// here with the same algorithm so libbinder_ndk.so's imports resolve.
#include <stdint.h>
#include <string.h>

#include <string>

// Not declared by A13's android-base/utf8.h (which only carries the Windows
// WideToUTF8 prototypes); these are the global-namespace helpers the
// device's libbinder exports and libbinder_ndk.so imports.

#include <fcntl.h>
#include <stdio.h>

#include <algorithm>
#include <string>

char* utf16_to_utf8(const std::u16string& in) {
  const auto last = in.end();
  auto iter = in.begin();

  std::string out;
  while (iter != last) {
    auto code = *iter++;
    if (code < 0x80) {
      out.push_back(code);
    } else if (code < 0x800) {
      out.push_back(0xC0 | (code >> 6));
      out.push_back(0x80 | (code & 0x3F));
    } else if (code < 0xD800 || code >= 0xE000) {
      out.push_back(0xE0 | (code >> 12));
      out.push_back(0x80 | ((code >> 6) & 0x3F));
      out.push_back(0x80 | (code & 0x3F));
    } else {
      auto value = static_cast<uint32_t>(code);
      if (iter == last) {
        return nullptr;  // Truncated sequence.
      }
      value = (value << 10) + (*iter++ & 0x3FF) + 0x10000;
      out.push_back(0xF0 | (value >> 18));
      out.push_back(0x80 | ((value >> 12) & 0x3F));
      out.push_back(0x80 | ((value >> 6) & 0x3F));
      out.push_back(0x80 | (value & 0x3F));
    }
  }

  char* ret = new char[out.size() + 1];
  memcpy(ret, out.c_str(), out.size() + 1);
  return ret;
}

char16_t* utf8_to_utf16(const std::string& in) {
  std::u16string out;
  const auto last = in.end();
  for (auto iter = in.begin(); iter != last; ++iter) {
    uint32_t value;
    if (static_cast<uint8_t>(*iter) < 0x80) {
      value = static_cast<uint8_t>(*iter);
    } else if ((static_cast<uint8_t>(*iter) >> 5) == 0x6) {
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x1F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else if ((static_cast<uint8_t>(*iter) >> 4) == 0xE) {
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 2)) & 0x0F) << 12) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x3F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else if ((static_cast<uint8_t>(*iter) >> 3) == 0x1E) {
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 3)) & 0x07) << 18) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 2)) & 0x3F) << 12) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x3F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else {
      return nullptr;  // Invalid lead byte.
    }

    if (value <= 0xFFFF) {
      out.push_back(static_cast<char16_t>(value));
    } else {
      value -= 0x10000;
      out.push_back(static_cast<char16_t>(0xD800 + (value >> 10)));
      out.push_back(static_cast<char16_t>(0xDC00 + (value & 0x3FF)));
    }
  }

  char16_t* ret = new char16_t[out.size() + 1];
  memcpy(ret, out.c_str(), (out.size() + 1) * sizeof(char16_t));
  return ret;
}

char* utf16_to_utf8_length(const char16_t* in, size_t length) {
  if (!in) return nullptr;

  const auto last = in + length;
  std::string out;
  for (auto iter = in; iter != last; ++iter) {
    auto code = *iter;
    if (code < 0x80) {
      out.push_back(code);
    } else if (code < 0x800) {
      out.push_back(0xC0 | (code >> 6));
      out.push_back(0x80 | (code & 0x3F));
    } else if (code < 0xD800 || code >= 0xE000) {
      out.push_back(0xE0 | (code >> 12));
      out.push_back(0x80 | ((code >> 6) & 0x3F));
      out.push_back(0x80 | (code & 0x3F));
    } else {
      auto value = static_cast<uint32_t>(code);
      if (++iter == last) {
        return nullptr;  // Truncated sequence.
      }
      value = (value << 10) + (*iter & 0x3FF) + 0x10000;
      out.push_back(0xF0 | (value >> 18));
      out.push_back(0x80 | ((value >> 12) & 0x3F));
      out.push_back(0x80 | ((value >> 6) & 0x3F));
      out.push_back(0x80 | (value & 0x3F));
    }
  }

  char* ret = new char[out.size() + 1];
  memcpy(ret, out.c_str(), out.size() + 1);
  return ret;
}

char16_t* utf8_to_utf16_length(const char* in, size_t length) {
  if (!in) return nullptr;

  const auto last = in + length;
  std::u16string out;
  for (auto iter = in; iter != last; ++iter) {
    uint32_t value;
    if (static_cast<uint8_t>(*iter) < 0x80) {
      value = static_cast<uint8_t>(*iter);
    } else if ((static_cast<uint8_t>(*iter) >> 5) == 0x6) {
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x1F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else if ((static_cast<uint8_t>(*iter) >> 4) == 0xE) {
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 2)) & 0x0F) << 12) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x3F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else if ((static_cast<uint8_t>(*iter) >> 3) == 0x1E) {
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      if (++iter == last) return nullptr;
      value = ((static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 3)) & 0x07) << 18) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 2)) & 0x3F) << 12) |
               (static_cast<uint32_t>(static_cast<uint8_t>(*(iter - 1)) & 0x3F) << 6) |
               (static_cast<uint8_t>(*iter) & 0x3F));
    } else {
      return nullptr;  // Invalid lead byte.
    }

    if (value <= 0xFFFF) {
      out.push_back(static_cast<char16_t>(value));
    } else {
      value -= 0x10000;
      out.push_back(static_cast<char16_t>(0xD800 + (value >> 10)));
      out.push_back(static_cast<char16_t>(0xDC00 + (value & 0x3FF)));
    }
  }

  char16_t* ret = new char16_t[out.size() + 1];
  memcpy(ret, out.c_str(), (out.size() + 1) * sizeof(char16_t));
  return ret;
}
