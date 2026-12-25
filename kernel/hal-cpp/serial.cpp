#include "serial.hpp"
namespace {
constexpr uint16_t port=0x3f8;
void out(uint16_t p,uint8_t v){asm volatile("outb %0,%1"::"a"(v),"Nd"(p));}
uint8_t in(uint16_t p){uint8_t v;asm volatile("inb %1,%0":"=a"(v):"Nd"(p));return v;}
void put(uint8_t v){for(unsigned n=0;n<100000;++n){if(in(port+5)&32){out(port,v);return;}}}
}
void hal::serial::init(){out(port+1,0);out(port+3,0x80);out(port,3);out(port+1,0);out(port+3,3);out(port+2,0xc7);out(port+4,3);}
void hal::serial::write_bytes(const uint8_t* p,size_t n){if(!p)return;for(size_t i=0;i<n;++i){if(p[i]==10)put(13);put(p[i]);}}
extern "C" void hal_serial_write_bytes(const uint8_t* p,size_t n){hal::serial::write_bytes(p,n);}
extern "C" [[noreturn]] void hal_halt_forever(){for(;;)asm volatile("cli; hlt":::"memory");}

extern "C" void hal_serial_init(){hal::serial::init();}

extern "C" int hal_serial_read_byte(){if(!(in(port+5)&1))return -1;return in(port);}
extern "C" void hal_cpu_relax(){asm volatile("pause");}

extern "C" uint32_t hal_pci_read(uint32_t address){
 if(!(address&0x80000000u)||(address&3u))return 0xffffffffu;
 uint32_t value;
 asm volatile("outl %0,%1"::"a"(address),"Nd"((uint16_t)0xcf8):"memory");
 asm volatile("inl %1,%0":"=a"(value):"Nd"((uint16_t)0xcfc):"memory");
 return value;
}
