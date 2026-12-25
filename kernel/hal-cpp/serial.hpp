#pragma once
#include <stdint.h>
#include <stddef.h>
namespace hal::serial { void init(); void write_bytes(const uint8_t*,size_t); }
