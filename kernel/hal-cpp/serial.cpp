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

extern "C" uint32_t hal_ata_read_sector(uint32_t lba,uint8_t* dst){
 if(!dst||lba>=0x10000000u)return 1;
 // Legacy primary master, LBA28, read only. Bounded polling.
 constexpr uint16_t base=0x1f0;
 uint8_t status=in(base+7);
 if(status==0xff||status==0)return 2;
 bool ready=false;
 for(unsigned i=0;i<1000000;++i){status=in(base+7);if(!(status&0x80)){ready=true;break;}}
 if(!ready)return 3;
 out(base+6,0xe0|((lba>>24)&15));
 for(unsigned i=0;i<4;++i)(void)in(0x3f6);
 ready=false;
 for(unsigned i=0;i<1000000;++i){status=in(base+7);if(!(status&0x80)&&(status&0x40)){ready=true;break;}}
 if(!ready)return 3;
 out(base+2,1);out(base+3,lba&255);out(base+4,(lba>>8)&255);out(base+5,(lba>>16)&255);out(base+7,0x20);
 ready=false;
 for(unsigned i=0;i<1000000;++i){status=in(base+7);if(status&0x80)continue;if(status&0x21)return 4;if(status&8){ready=true;break;}}
 if(!ready)return 3;
 for(unsigned i=0;i<256;++i){uint16_t v;asm volatile("inw %1,%0":"=a"(v):"Nd"(base):"memory");dst[2*i]=v&255;dst[2*i+1]=v>>8;}
 return 0;
}
