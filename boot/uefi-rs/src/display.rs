//! Direct GOP console after ExitBootServices. All dimensions are in physical
//! pixels. No framebuffer reads or allocation in the text output path.
use core::{
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};
use linwin_executive::boot::BootInfo;

const BG: u32 = 0x0b1322;
const BAR: u32 = 0x12223a;
const TEXT: u32 = 0xe3ecfd;
const FAINT: u32 = 0x93afce;
const CYAN: u32 = 0x5de4cd;
const BLUE: u32 = 0x408aff;
const COLS: usize = 160;
const ROWS: usize = 52;

// Five bits per row, most significant pixel on the left.
fn glyph(c: u8) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 14],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b' ' => [0, 0, 0, 0, 0, 0, 0],
        b'.' => [0, 0, 0, 0, 0, 12, 12],
        b',' => [0, 0, 0, 0, 0, 4, 8],
        b':' => [0, 4, 4, 0, 4, 4, 0],
        b';' => [0, 4, 4, 0, 4, 4, 8],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b'=' => [0, 0, 31, 0, 31, 0, 0],
        b'_' => [0, 0, 0, 0, 0, 0, 31],
        b'|' => [4, 4, 4, 4, 4, 4, 4],
        b'>' => [0, 16, 8, 4, 8, 16, 0],
        b'<' => [0, 1, 2, 4, 2, 1, 0],
        b'(' => [2, 4, 8, 8, 8, 4, 2],
        b')' => [8, 4, 2, 2, 2, 4, 8],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b'?' => [14, 17, 1, 2, 4, 0, 4],
        b'#' => [10, 10, 31, 10, 31, 10, 10],
        b'^' => [4, 10, 17, 0, 0, 0, 0],
        b'*' => [0, 17, 10, 31, 10, 17, 0],
        b'%' => [25, 25, 2, 4, 8, 19, 19],
        _ => [31, 17, 21, 17, 21, 17, 31],
    }
}

struct Screen {
    addr: usize,
    stride: usize,
    width: usize,
    height: usize,
    rgb: bool,
    scale: usize,
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    cells: [[u8; COLS]; ROWS],
}

static BUSY: AtomicBool = AtomicBool::new(false);
static mut SCREEN: Screen = Screen {
    addr: 0,
    stride: 0,
    width: 0,
    height: 0,
    rgb: false,
    scale: 1,
    cols: 0,
    rows: 0,
    x: 0,
    y: 0,
    cells: [[0; COLS]; ROWS],
};

fn with_screen(f: impl FnOnce(&mut Screen)) {
    // Never block a fatal exception trying to re-enter the display path.
    if BUSY.swap(true, Ordering::Acquire) {
        return;
    }
    // SAFETY: all access is inside this critical section. No reference escapes.
    unsafe {
        f(&mut *ptr::addr_of_mut!(SCREEN));
    }
    BUSY.store(false, Ordering::Release);
}

impl Screen {
    fn rect(&self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        let pixel = if self.rgb {
            color.swap_bytes() >> 8
        } else {
            color
        };
        for row in y..y.saturating_add(h).min(self.height) {
            for col in x..x.saturating_add(w).min(self.width) {
                // SAFETY: BootInfo validated base, stride and byte length.
                // Pixel coordinates are clipped to the visible area.
                unsafe {
                    ptr::write_volatile(
                        (self.addr as *mut u32).add(row * self.stride + col),
                        pixel,
                    );
                }
            }
        }
    }

    fn character(&self, x: usize, y: usize, size: usize, c: u8, color: u32) {
        for (dy, bits) in glyph(c).iter().enumerate() {
            for dx in 0..5 {
                if bits & (16 >> dx) != 0 {
                    self.rect(x + dx * size, y + dy * size, size, size, color);
                }
            }
        }
    }
    fn label(&self, x: usize, y: usize, size: usize, text: &[u8], color: u32) {
        for (index, c) in text.iter().enumerate() {
            self.character(x + index * 6 * size, y, size, *c, color);
        }
    }
    fn prompt(&self, bytes: &[u8]) {
        let s = self.scale;
        let y = self.height - 24 * s;
        self.rect(0, y, self.width, 24 * s, BAR);
        self.label(12 * s, y + 8 * s, s, b">", CYAN);
        self.label(24 * s, y + 8 * s, s, bytes, TEXT);
        self.rect((24 + bytes.len() * 6) * s, y + 16 * s, 5 * s, s, CYAN);
        self.label(self.width - 54 * s, y + 8 * s, s, b"ENTER", FAINT);
    }

    fn clear(&mut self) {
        self.x = 0;
        self.y = 0;
        self.cells.fill([b' '; COLS]);
        let s = self.scale;
        self.rect(0, 42 * s, self.width, self.height - 66 * s, BG);
    }

    fn advance(&mut self) {
        self.x = 0;
        if self.y + 1 < self.rows {
            self.y += 1;
            return;
        }
        self.cells.copy_within(1..self.rows, 0);
        self.cells[self.rows - 1].fill(b' ');
        let s = self.scale;
        self.rect(0, 42 * s, self.width, self.height - 66 * s, BG);
        for row in 0..self.rows {
            self.label(
                12 * s,
                (46 + row * 11) * s,
                s,
                &self.cells[row][..self.cols],
                TEXT,
            );
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        let s = self.scale;
        for &c in bytes {
            if c == b'\r' {
                continue;
            }
            if c == b'\n' {
                self.advance();
                continue;
            }
            if self.x == self.cols {
                self.advance();
            }
            self.cells[self.y][self.x] = c;
            self.character((12 + 6 * self.x) * s, (46 + 11 * self.y) * s, s, c, TEXT);
            self.x += 1;
        }
    }
}

pub fn init(info: &BootInfo, keyboard: bool, uart: bool) {
    if !info.valid()
        || info.framebuffer == 0
        || info.width < 640
        || info.height < 400
        || info.width > 4096
        || info.height > 2160
    {
        return;
    }
    with_screen(|screen| {
        let s = if info.width >= 1920 && info.height >= 1000 {
            3
        } else if info.width >= 960 && info.height >= 600 {
            2
        } else {
            1
        };
        let w = info.width as usize;
        let h = info.height as usize;
        screen.addr = info.framebuffer as usize;
        screen.stride = info.stride as usize;
        screen.width = w;
        screen.height = h;
        screen.rgb = info.pixel_format == 0;
        screen.scale = s;
        screen.cols = ((w / s - 24) / 6).min(COLS);
        screen.rows = ((h / s - 74) / 11).min(ROWS);
        screen.rect(0, 0, w, 42 * s, BAR);
        screen.rect(0, 0, w, 2 * s, BLUE);
        for n in 0..3 {
            screen.rect(
                (12 + n * 5) * s,
                (14 - n * 3) * s,
                3 * s,
                (6 + n * 3) * s,
                if n == 2 { CYAN } else { BLUE },
            );
        }
        screen.label(32 * s, 7 * s, 2 * s, b"LIN-WIN", TEXT);
        screen.label(130 * s, 12 * s, s, b"EXECUTIVE   /   X64 UEFI", FAINT);
        screen.label(
            w - 90 * s,
            12 * s,
            s,
            match (keyboard, uart) {
                (true, true) => b"PS/2 + COM1",
                (true, false) => b"PS/2 ONLY",
                (false, true) => b"COM1 ONLY",
                (false, false) => b"NO INPUT",
            },
            CYAN,
        );
        screen.label(
            12 * s,
            28 * s,
            s,
            b"MEM   HEAP   LOG   TASKS   TIME   VIDEO   KEYS   PCI   USER   IPC   HELP",
            TEXT,
        );
        screen.clear();
        screen.prompt(b"");
    });
}

pub fn write(bytes: &[u8]) {
    with_screen(|s| {
        if s.addr != 0 {
            s.write(bytes)
        }
    });
}

pub fn prompt(bytes: &[u8]) {
    with_screen(|s| {
        if s.addr != 0 {
            s.prompt(bytes)
        }
    });
}

pub fn clear() {
    with_screen(|s| {
        if s.addr != 0 {
            s.clear()
        }
    });
}
