#![no_std]
#![forbid(unsafe_code)]
pub const READ:u32=1;
pub const WRITE:u32=2;
pub const SIGNAL:u32=4;
pub const TRANSFER:u32=8;
pub const RIGHTS:u32=READ|WRITE|SIGNAL|TRANSFER;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Invalid, Denied, Full, Empty }
#[repr(C)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Handle { pub slot:u32, pub generation:u32 }
#[derive(Clone,Copy)]
struct Entry { object:u64, rights:u32, generation:u32, live:bool }
const EMPTY:Entry=Entry{object:0,rights:0,generation:0,live:false};
pub struct Table<const N:usize>{entries:[Entry;N]}
impl<const N:usize> Table<N>{
 pub const fn new()->Self{Self{entries:[EMPTY;N]}}
 pub fn insert(&mut self,object:u64,rights:u32)->Result<Handle,Error>{
  if object==0||rights==0||rights & !RIGHTS !=0{return Err(Error::Invalid)}
  for (i,e) in self.entries.iter_mut().enumerate(){
   if !e.live && e.generation<u32::MAX && i<=u32::MAX as usize{
    e.generation+=1;e.object=object;e.rights=rights;e.live=true;
    return Ok(Handle{slot:i as u32,generation:e.generation})
   }
  } Err(Error::Full)
 }
 fn entry(&self,h:Handle)->Result<Entry,Error>{
  let e=*self.entries.get(h.slot as usize).ok_or(Error::Invalid)?;
  if !e.live||e.generation!=h.generation{return Err(Error::Invalid)} Ok(e)
 }
 pub fn resolve(&self,h:Handle,required:u32)->Result<u64,Error>{
  let e=self.entry(h)?;
  if required==0||required & !e.rights !=0{return Err(Error::Denied)} Ok(e.object)
 }
 pub fn duplicate(&mut self,h:Handle,rights:u32)->Result<Handle,Error>{
  let e=self.entry(h)?;
  if e.rights & TRANSFER==0||rights==0||rights & !e.rights !=0{return Err(Error::Denied)}
  self.insert(e.object,rights)
 }
 pub fn close(&mut self,h:Handle)->Result<(),Error>{
  self.entry(h)?;let e=&mut self.entries[h.slot as usize];e.live=false;e.object=0;e.rights=0;Ok(())
 }
}
#[repr(C)]
#[derive(Clone,Copy)]
pub struct Message { pub opcode:u32,pub length:u32,pub payload:[u8;64] }
const BLANK:Message=Message{opcode:0,length:0,payload:[0;64]};
pub struct Mailbox<const N:usize>{items:[Message;N],head:usize,len:usize}
impl<const N:usize> Mailbox<N>{
 pub const fn new()->Self{Self{items:[BLANK;N],head:0,len:0}}
 pub fn send(&mut self,mut m:Message)->Result<(),Error>{
  if m.length>64||m.opcode==0{return Err(Error::Invalid)}
  if self.len==N{return Err(Error::Full)}
  m.payload[m.length as usize..].fill(0);
  let tail=(self.head+self.len)%N;self.items[tail]=m;self.len+=1;Ok(())
 }
 pub fn front(&self)->Result<&Message,Error>{
  if self.len==0{return Err(Error::Empty)}
  Ok(&self.items[self.head])
 }
 pub fn receive(&mut self)->Result<Message,Error>{
  if self.len==0{return Err(Error::Empty)}
  let m=self.items[self.head];self.items[self.head]=BLANK;self.head=(self.head+1)%N;self.len-=1;Ok(m)
 }
}

pub mod boot;

pub mod pmm;
pub mod frames;
pub mod stack_map;
pub mod wx;
pub mod paging;
pub mod vfs;
pub mod sched;
pub mod drivers;

pub mod executable;
pub mod user_memory;
pub mod user_task;
pub mod channel;
pub mod ramdisk;

pub mod memfs;
pub mod surface;

pub mod elf_load;

pub mod pe_load;
pub mod packet;

pub mod partition;

pub mod gpt;
pub mod fat;

pub mod udp;
pub mod windows;

pub mod tcp;

pub mod ethernet;

pub mod fat_dir;

pub mod net_rx;

pub mod arp;

pub mod icmp;

pub mod fat_chain;

pub mod ipv4_tx;

pub mod ethernet_tx;

pub mod ping;

pub mod arp_tx;

pub mod udp_tx;

pub mod ipv6;

pub mod route;

pub mod arp_cache;

pub mod pcm;

pub mod block_range;

pub mod ntfs_bpb;

pub mod ext_super;

pub mod event_queue;

pub mod pci_class;

pub mod dns_header;

pub mod dns_name;

pub mod dhcp_options;

pub mod pcm_gain;

pub mod pci_bar;

pub mod rect;

pub mod dns_query;

pub mod dhcp_message;

pub mod ps2_keys;

pub mod virtio_status;

pub mod nvme_capacity;

pub mod file_access;

pub mod ahci_fis;

pub mod nvme_read;

pub mod virtio_block;

pub mod acpi_table;

pub mod rsdp;

pub mod gdt;

pub mod idt_gate;

pub mod page_indices;

pub mod page_offset;

pub mod page_span;

pub mod tss_descriptor;

pub mod pit_divisor;

pub mod pci_address;

pub mod dma_range;

pub mod checksum16;

pub mod crc32;

pub mod align_checked;

pub mod io_range;

pub mod mmio_range;

pub mod elf_auxv;

pub mod pci_ecam;

pub mod acpi_madt;

pub mod virtq_layout;

pub mod virtq_desc;

pub mod ahci_prdt;

pub mod nvme_completion;

pub mod fat_lfn;

pub mod fat_lfn_checksum;

pub mod ext_dir;

pub mod ntfs_fixup;

pub mod gpt_overlap;

pub mod block_slice;

pub mod tcp_sequence;

pub mod tcp_options;

pub mod ipv4_prefix;

pub mod udp_checksum;

pub mod dns_label_decode;

pub mod dhcp_lease;

pub mod pixel_blend;

pub mod pcm_mix;

pub mod syscall_filter;

pub mod pe_reloc;

pub mod elf_rela;

pub mod ring3_flags;

pub mod canonical_va;

pub mod user_span;

pub mod page_permissions;

pub mod cr3_value;

pub mod exception_vector;

pub mod page_fault;

pub mod segment_selector;

pub mod pic_mask;

pub mod apic_icr;

pub mod deadline_ticks;

pub mod nvme_doorbell;

pub mod ahci_signature;

pub mod virtq_used;

pub mod pci_cap_chain;

pub mod usb_descriptor;

pub mod usb_setup;

pub mod xhci_trb;

pub mod ata_identify;

pub mod acpi_mcfg;

pub mod dma_boundary;

pub mod ext_extent;

pub mod ntfs_run;

pub mod fat_timestamp;

pub mod path_component;

pub mod gpt_guid;

pub mod ext_inode_location;

pub mod ntfs_record_size;

pub mod fat_short_name;

pub mod block_geometry;

pub mod gpt_entry_crc;

pub mod tcp_checksum;

pub mod ipv6_prefix;

pub mod ipv4_fragment;

pub mod ethernet_multicast;

pub mod socket_ports;

pub mod elf_dynamic;

pub mod pe_import;

pub mod elf_string;

pub mod pe_thunk;

pub mod user_stack;

pub mod heap;
