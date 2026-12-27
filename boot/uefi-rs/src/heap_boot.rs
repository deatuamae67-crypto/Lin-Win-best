//! An early, bounded heap. Storage belongs to the loaded image, so it remains
//! outside the physical frame pool even if usable RAM is discontiguous.
use super::{decimal, halt, serial};
use core::sync::atomic::{AtomicBool, Ordering};
use linwin_executive::{
    heap::Heap,
    memfs::MemFs,
    sched::RoundRobin,
    vfs::{InodeId, NeutralFs},
    Error,
};

const PAGE: usize = 4096;
const SIZE: usize = 4 * PAGE;
type MonitorHeap = Heap<'static, 64>;

#[repr(align(4096))]
struct Storage([u8; SIZE]);
static mut ARENA: Storage = Storage([0; SIZE]);
static CLAIMED: AtomicBool = AtomicBool::new(false);

fn fail() -> ! {
    serial(b"ERROR kernel heap\n");
    halt()
}

pub fn init(scheduler: &mut RoundRobin<4>) -> MonitorHeap {
    if CLAIMED.swap(true, Ordering::AcqRel) {
        fail();
    }
    // SAFETY: this is the only access to ARENA. CLAIMED is never reset.
    // Neither the physical allocator nor a second caller can reuse this storage.
    let storage = unsafe { &mut (*core::ptr::addr_of_mut!(ARENA)).0 };
    let mut heap = Heap::new(storage);
    if exercise(&mut heap, scheduler).is_err() {
        fail();
    }
    heap
}

fn exercise(heap: &mut MonitorHeap, scheduler: &mut RoundRobin<4>) -> Result<(), Error> {
    // Use real scheduler slots but do not switch away from the boot task.
    scheduler.add(2)?;
    scheduler.add(3)?;
    let first = heap.allocate(2, PAGE, PAGE)?;
    let survivor = heap.allocate(3, PAGE, PAGE)?;
    heap.allocate(2, PAGE, PAGE)?;
    heap.allocate(3, PAGE, PAGE)?;
    heap.get(2, first)?.fill(0xa5);
    heap.get(3, survivor)?.fill(0x5a);
    if heap.allocate(2, 1, 1) != Err(Error::Full)
        || heap.free(3, first) != Err(Error::Denied)
        || scheduler.terminate(2, heap)? != 2
    {
        return Err(Error::Invalid);
    }
    let fragmented = heap.stats();
    if heap.allocate(3, PAGE + 1, 1) != Err(Error::Full)
        || heap.get(3, survivor)?.iter().any(|b| *b != 0x5a)
        || heap.get(2, first).is_ok()
        || scheduler.terminate(3, heap)? != 2
    {
        return Err(Error::Invalid);
    }
    heap.with_buffer(1, SIZE, PAGE, |bytes| {
        if bytes.iter().any(|b| *b != 0) {
            return Err(Error::Invalid);
        }
        Ok(())
    })?;
    let restored = heap.stats();
    serial(b"INFO heap fragmented free=");
    decimal(fragmented.free as u64);
    serial(b" largest=");
    decimal(fragmented.largest as u64);
    serial(b" restored=");
    decimal(restored.largest as u64);
    serial(b" (h for heap stats)\n");
    Ok(())
}

pub fn stats(heap: &MonitorHeap) {
    let report = heap.stats();
    serial(b"Heap: blocks=");
    decimal(report.blocks as u64);
    serial(b" free=");
    decimal(report.free as u64);
    serial(b" largest=");
    decimal(report.largest as u64);
    serial(b"\n");
}

pub fn read_log(heap: &mut MonitorHeap, fs: &MemFs<4, 256>) {
    let result = heap.with_buffer(1, 256, 16, |buf| {
        let node = fs.lookup(InodeId(1), b"boot.log")?;
        let n = fs.read(node, 0, buf)?;
        serial(&buf[..n]);
        serial(b"\n");
        Ok(())
    });
    if result.is_err() {
        serial(b"ERROR boot log read\n");
    }
}
