#pragma once
#include <stdint.h>
#include <stddef.h>
namespace hal::serial { void init(); void write_bytes(const uint8_t*,size_t); }
extern "C" int hal_ps2_init();
extern "C" int hal_ps2_read_byte();
