//! # vgpu — the deterministic GPU device model
//!
//! Implements the frozen GPU contract in `docs/specs/MEMORY-MAP.md` §3–4: a 640×480 RGBA
//! framebuffer ([`Vram`]), the MMIO control register block plus the four 4 KiB spark program
//! slots ([`Gpu`]), and the 32-byte command ring with `FILL`, `LINE`, `TRI`, `SPRITE`, `SHADE`
//! and `PRESENT`.
//!
//! The crate performs no host I/O — no filesystem, environment, threads, clocks or randomness —
//! and has a single dependency, [`vcpu`], for the [`Device`] and [`Memory`] traits. Output is a
//! pure function of the register/ring state and the injected memory, so frames are reproducible.
//! Spark execution ([`vm::execute`]) never advances the CPU tick counter: it runs entirely inside
//! one synchronous [`Gpu::process_pending`] call.
//!
//! GPU MMIO does **not** own pixels: the GPU writes every covered pixel through
//! `mem.write32(FB_BASE + (y*640 + x)*4, color)`, so the runner decides whether [`Vram`] or some
//! other memory provides the framebuffer.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core::any::Any;
use core::fmt;

use vcpu::{Device, Memory};

pub mod lut;
pub mod vm;

/// Framebuffer base address (`docs/specs/MEMORY-MAP.md` §1).
pub const FB_BASE: u32 = 0x0040_0000;
/// Framebuffer width in pixels.
pub const FB_WIDTH: u32 = 640;
/// Framebuffer height in pixels.
pub const FB_HEIGHT: u32 = 480;
/// Framebuffer size in bytes (640 × 480 × 4).
pub const FB_SIZE: u32 = FB_WIDTH * FB_HEIGHT * 4;
/// GPU control register base address.
pub const GPU_BASE: u32 = 0x0060_0000;
/// GPU MMIO window size: control registers plus the spark window.
pub const GPU_SIZE: u32 = 0x5000;
/// Spark program window base address (inside the GPU window).
pub const SPARK_BASE: u32 = 0x0060_1000;
/// Number of spark program slots.
pub const SPARK_SLOT_COUNT: usize = 4;
/// Size of one spark program slot in bytes.
pub const SPARK_SLOT_SIZE: u32 = 0x1000;

// Control register byte offsets (word registers).
const STATUS: u32 = 0x00;
const IRQ_ACK: u32 = 0x04;
const CMD_HEAD: u32 = 0x08;
const CMD_TAIL: u32 = 0x0C;
const RING_BASE: u32 = 0x10;
const RING_SIZE: u32 = 0x14;
const FB_WIDTH_REG: u32 = 0x18;
const FB_HEIGHT_REG: u32 = 0x1C;
const FRAME_COUNT: u32 = 0x20;
const SUBMIT: u32 = 0x24;

// Spark window byte offsets.
const PROG_SEL: u32 = 0x1000;
const SPARK_ADDR: u32 = 0x1004;
const SPARK_DATA: u32 = 0x1008;
const SPARK_LEN: u32 = 0x100C;
const EXEC_NOTE: u32 = 0x1010;

const STATUS_READY: u32 = 0b100;
const KEY_OPAQUE: u32 = 0xFFFF_FFFF;
const MAX_RING_SIZE: u32 = 256;
const RECORD_BYTES: u32 = 32;

/// The 640×480 RGBA8888 framebuffer, zeroed at reset.
#[derive(Clone)]
pub struct Vram {
    pixels: Vec<u8>,
}

impl Vram {
    /// Creates a zeroed framebuffer.
    pub fn new() -> Self {
        Self {
            pixels: vec![0; FB_SIZE as usize],
        }
    }

    /// Immutable framebuffer bytes (`R, G, B, A` per pixel, row-major).
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Mutable framebuffer bytes.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }
}

impl Default for Vram {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Vram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vram")
            .field("bytes", &self.pixels.len())
            .finish()
    }
}

impl Device for Vram {
    fn read8(&mut self, addr: u32) -> u8 {
        let offset = addr.wrapping_sub(FB_BASE) as usize;
        self.pixels.get(offset).copied().unwrap_or(0)
    }

    fn write8(&mut self, addr: u32, value: u8) {
        let offset = addr.wrapping_sub(FB_BASE) as usize;
        if let Some(slot) = self.pixels.get_mut(offset) {
            *slot = value;
        }
    }

    fn clone_device(&self) -> Box<dyn Device> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The GPU device: control registers, ring state and four spark program slots.
#[derive(Clone)]
pub struct Gpu {
    head: u32,
    tail: u32,
    ring_base: u32,
    ring_size: u32,
    frame_count: u32,
    pending: bool,
    busy: bool,
    prog_sel: u32,
    addr: u32,
    lengths: [u32; SPARK_SLOT_COUNT],
    slots: [[u8; SPARK_SLOT_SIZE as usize]; SPARK_SLOT_COUNT],
}

impl Gpu {
    /// Creates an idle GPU with all registers and program slots zeroed.
    pub fn new() -> Self {
        Self {
            head: 0,
            tail: 0,
            ring_base: 0,
            ring_size: 0,
            frame_count: 0,
            pending: false,
            busy: false,
            prog_sel: 0,
            addr: 0,
            lengths: [0; SPARK_SLOT_COUNT],
            slots: [[0; SPARK_SLOT_SIZE as usize]; SPARK_SLOT_COUNT],
        }
    }

    /// `true` when a non-zero `SUBMIT` write has not been processed yet.
    pub fn submit_pending(&self) -> bool {
        self.pending
    }

    /// Number of `PRESENT` commands executed so far.
    pub fn frame_count(&self) -> u32 {
        self.frame_count
    }

    /// Executes every published but unprocessed ring entry, then clears the pending flag.
    ///
    /// Does nothing when no `SUBMIT` is pending (idempotent). The drain is synchronous and
    /// ordered; spark work runs entirely here and never advances the CPU tick counter.
    pub fn process_pending(&mut self, mem: &mut dyn Memory) {
        if !self.pending {
            return;
        }
        self.pending = false;
        self.busy = true;

        if is_valid_ring_size(self.ring_size) {
            let size = self.ring_size;
            let published = self.head.wrapping_sub(self.tail);
            // A full/overflowed ring executes only the last `size` published entries.
            let count = published.min(size).min(MAX_RING_SIZE);
            let mask = size - 1;
            let mut index = self.head.wrapping_sub(count);
            self.tail = index;

            let mut executed = 0;
            while executed < count {
                let record_addr = self
                    .ring_base
                    .wrapping_add((index & mask).wrapping_mul(RECORD_BYTES));
                let Some(record) = read_record(mem, record_addr) else {
                    // An unreadable record stays pending: stop here with TAIL on its index.
                    break;
                };
                self.execute(&record, mem);
                index = index.wrapping_add(1);
                self.tail = index;
                executed += 1;
            }
        }

        self.busy = false;
    }

    fn offset(addr: u32) -> u32 {
        addr.wrapping_sub(GPU_BASE)
    }

    fn read_register(&self, word: u32) -> u32 {
        match word {
            STATUS => STATUS_READY | u32::from(self.busy),
            IRQ_ACK => 0,
            CMD_HEAD => self.head,
            CMD_TAIL => self.tail,
            RING_BASE => self.ring_base,
            RING_SIZE => self.ring_size,
            FB_WIDTH_REG => FB_WIDTH,
            FB_HEIGHT_REG => FB_HEIGHT,
            FRAME_COUNT => self.frame_count,
            SUBMIT => 0,
            PROG_SEL => self.prog_sel,
            SPARK_ADDR => self.addr,
            SPARK_DATA => 0,
            SPARK_LEN => self
                .lengths
                .get(self.prog_sel as usize)
                .copied()
                .unwrap_or(0),
            EXEC_NOTE => 0,
            _ => 0,
        }
    }

    fn write_register(&mut self, word: u32, value: u32) {
        match word {
            CMD_HEAD => self.head = value,
            RING_BASE => {
                if value.is_multiple_of(4) {
                    self.ring_base = value;
                }
            }
            RING_SIZE => {
                if is_valid_ring_size(value) {
                    self.ring_size = value;
                }
            }
            SUBMIT => {
                if value != 0 {
                    self.pending = true;
                }
            }
            PROG_SEL => {
                if value < SPARK_SLOT_COUNT as u32 {
                    self.prog_sel = value;
                }
            }
            SPARK_ADDR => {
                if value < SPARK_SLOT_SIZE {
                    self.addr = value;
                }
            }
            SPARK_LEN => {
                if (1..=SPARK_SLOT_SIZE).contains(&value)
                    && let Some(length) = self.lengths.get_mut(self.prog_sel as usize)
                {
                    *length = value;
                }
            }
            // Write-only, read-only, or reserved: ignore.
            _ => {}
        }
    }

    /// Stores consecutive bytes of a wide `DATA` write at the current spark `ADDR`.
    ///
    /// `ADDR` never auto-increments. A wide write whose byte range leaves the 4 KiB slot is
    /// dropped entirely (no partial store).
    fn write_spark_bytes(&mut self, bytes: &[u8]) {
        let start = self.addr as usize;
        let Some(end) = start.checked_add(bytes.len()) else {
            return;
        };
        if end > SPARK_SLOT_SIZE as usize {
            return;
        }
        let Some(slot) = self.slots.get_mut(self.prog_sel as usize) else {
            return;
        };
        let Some(target) = slot.get_mut(start..end) else {
            return;
        };
        target.copy_from_slice(bytes);
    }

    /// Reads the eight words of one ring record, or `None` if any word is unreadable.
    fn execute(&mut self, record: &[u32; 8], mem: &mut dyn Memory) {
        match record[0] {
            1 => self.fill(record, mem),
            2 => self.line(record, mem),
            3 => self.triangle(record, mem),
            4 => self.sprite(record, mem),
            5 => self.shade(record, mem),
            6 => self.frame_count = self.frame_count.wrapping_add(1),
            // Reserved ops (and anything else) are completed and ignored.
            _ => {}
        }
    }

    fn fill(&self, record: &[u32; 8], mem: &mut dyn Memory) {
        let (x0, y0) = xy(record[1]);
        let (w, h) = wh(record[2]);
        let color = record[3];
        let (x_start, x_end) = clip_span(x0, w, i64::from(FB_WIDTH));
        let (y_start, y_end) = clip_span(y0, h, i64::from(FB_HEIGHT));
        for y in y_start..y_end {
            for x in x_start..x_end {
                put_pixel(mem, x, y, color);
            }
        }
    }

    fn line(&self, record: &[u32; 8], mem: &mut dyn Memory) {
        let (x0, y0) = xy(record[1]);
        let (x1, y1) = xy(record[2]);
        let color = record[3];
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let (mut x, mut y) = (x0, y0);
        loop {
            put_pixel(mem, x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn triangle(&self, record: &[u32; 8], mem: &mut dyn Memory) {
        let (x0, y0) = xy(record[1]);
        let (x1, y1) = xy(record[2]);
        let (x2, y2) = xy(record[3]);
        let color = record[4];

        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if area == 0 {
            return;
        }
        // Normalize the winding so clockwise and counter-clockwise inputs rasterize identically.
        let (x1, y1, x2, y2) = if area < 0 {
            (x2, y2, x1, y1)
        } else {
            (x1, y1, x2, y2)
        };

        let edges = [
            Edge::new(x0, y0, x1, y1),
            Edge::new(x1, y1, x2, y2),
            Edge::new(x2, y2, x0, y0),
        ];

        let min_x = x0.min(x1).min(x2).clamp(0, i64::from(FB_WIDTH) - 1);
        let max_x = x0.max(x1).max(x2).clamp(0, i64::from(FB_WIDTH) - 1);
        let min_y = y0.min(y1).min(y2).clamp(0, i64::from(FB_HEIGHT) - 1);
        let max_y = y0.max(y1).max(y2).clamp(0, i64::from(FB_HEIGHT) - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if edges.iter().all(|edge| edge.covers(x, y)) {
                    put_pixel(mem, x, y, color);
                }
            }
        }
    }

    fn sprite(&self, record: &[u32; 8], mem: &mut dyn Memory) {
        let src = record[1];
        let (dst_x, dst_y) = xy(record[2]);
        let (w, h) = wh(record[3]);
        let key = record[4];
        if w == 0 || h == 0 {
            return;
        }

        // All-or-nothing source fetch: validate the whole range before allocating/copying.
        let pixels = w as u64 * h as u64;
        let bytes = pixels * 4;
        let Ok(bytes_u32) = u32::try_from(bytes) else {
            return;
        };
        if bytes > u64::from(mem.size()) {
            return;
        }
        let Some(end) = src.checked_add(bytes_u32) else {
            return;
        };
        if end > mem.size() {
            return;
        }

        let total = bytes as usize;
        let mut source: Vec<u8> = Vec::new();
        if source.try_reserve_exact(total).is_err() {
            return;
        }
        source.resize(total, 0);
        if !mem.read_bytes(src, &mut source) {
            return;
        }

        let (x_start, x_end) = clip_span(dst_x, w, i64::from(FB_WIDTH));
        let (y_start, y_end) = clip_span(dst_y, h, i64::from(FB_HEIGHT));
        for y in y_start..y_end {
            for x in x_start..x_end {
                let source_x = (x - dst_x) as u64;
                let source_y = (y - dst_y) as u64;
                let index = ((source_y * w as u64 + source_x) * 4) as usize;
                let Some(chunk) = source.get(index..index + 4) else {
                    continue;
                };
                let color = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                if key != KEY_OPAQUE && color == key {
                    continue;
                }
                put_pixel(mem, x, y, color);
            }
        }
    }

    fn shade(&self, record: &[u32; 8], mem: &mut dyn Memory) {
        let slot = record[1];
        if slot >= SPARK_SLOT_COUNT as u32 {
            return;
        }
        let slot = slot as usize;
        let length = self.lengths.get(slot).copied().unwrap_or(0) as usize;
        if length == 0 {
            return;
        }
        let program = self.slots.get(slot).and_then(|bytes| bytes.get(..length));
        let Some(program) = program else {
            return;
        };

        let (x0, y0) = xy(record[2]);
        let (w, h) = wh(record[3]);
        if w == 0 || h == 0 {
            return;
        }
        let (x_start, x_end) = clip_span(x0, w, i64::from(FB_WIDTH));
        let (y_start, y_end) = clip_span(y0, h, i64::from(FB_HEIGHT));

        for y in y_start..y_end {
            for x in x_start..x_end {
                let inputs = [
                    ((x as u32) << 16) as i32,
                    ((y as u32) << 16) as i32,
                    ((w as u32) << 16) as i32,
                    ((h as u32) << 16) as i32,
                    record[4] as i32,
                    record[5] as i32,
                    record[6] as i32,
                    record[7] as i32,
                ];
                let color = vm::execute(program, inputs);
                put_pixel(mem, x, y, color);
            }
        }
    }
}

impl Default for Gpu {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Gpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gpu")
            .field("head", &self.head)
            .field("tail", &self.tail)
            .field("ring_base", &self.ring_base)
            .field("ring_size", &self.ring_size)
            .field("frame_count", &self.frame_count)
            .field("pending", &self.pending)
            .field("busy", &self.busy)
            .field("prog_sel", &self.prog_sel)
            .field("addr", &self.addr)
            .field("lengths", &self.lengths)
            .finish_non_exhaustive()
    }
}

impl Device for Gpu {
    fn read8(&mut self, addr: u32) -> u8 {
        let offset = Self::offset(addr);
        let word = self.read_register(offset & !3);
        ((word >> ((offset & 3) * 8)) & 0xFF) as u8
    }

    fn write8(&mut self, addr: u32, value: u8) {
        let offset = Self::offset(addr);
        if (offset & !3) == SPARK_DATA {
            self.write_spark_bytes(&[value]);
            return;
        }
        let word = offset & !3;
        let shift = (offset & 3) * 8;
        let old = self.read_register(word);
        let merged = (old & !(0xFFu32 << shift)) | (u32::from(value) << shift);
        self.write_register(word, merged);
    }

    fn read16(&mut self, addr: u32) -> u16 {
        let offset = Self::offset(addr);
        let word = self.read_register(offset & !3);
        (word >> ((offset & 2) * 8)) as u16
    }

    fn write16(&mut self, addr: u32, value: u16) {
        let offset = Self::offset(addr);
        if (offset & !3) == SPARK_DATA {
            self.write_spark_bytes(&value.to_le_bytes());
            return;
        }
        let word = offset & !3;
        let shift = (offset & 2) * 8;
        let mask = 0xFFFFu32 << shift;
        let old = self.read_register(word);
        let merged = (old & !mask) | ((u32::from(value) << shift) & mask);
        self.write_register(word, merged);
    }

    fn read32(&mut self, addr: u32) -> u32 {
        self.read_register(Self::offset(addr) & !3)
    }

    fn write32(&mut self, addr: u32, value: u32) {
        let offset = Self::offset(addr);
        if (offset & !3) == SPARK_DATA {
            self.write_spark_bytes(&value.to_le_bytes());
            return;
        }
        self.write_register(offset & !3, value);
    }

    fn clone_device(&self) -> Box<dyn Device> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

fn is_valid_ring_size(value: u32) -> bool {
    value != 0 && value <= MAX_RING_SIZE && value.is_power_of_two()
}

fn read_record(mem: &dyn Memory, addr: u32) -> Option<[u32; 8]> {
    let mut record = [0u32; 8];
    for (index, word) in record.iter_mut().enumerate() {
        let at = addr.wrapping_add((index as u32) * 4);
        *word = mem.read32(at)?;
    }
    Some(record)
}

fn xy(packed: u32) -> (i64, i64) {
    (
        i64::from(packed & 0xFFFF),
        i64::from((packed >> 16) & 0xFFFF),
    )
}

fn wh(packed: u32) -> (i64, i64) {
    (
        i64::from(packed & 0xFFFF),
        i64::from((packed >> 16) & 0xFFFF),
    )
}

/// Clips `[start, start + len)` to `[0, limit)`.
fn clip_span(start: i64, len: i64, limit: i64) -> (i64, i64) {
    (
        start.clamp(0, limit),
        start.saturating_add(len).clamp(0, limit),
    )
}

fn put_pixel(mem: &mut dyn Memory, x: i64, y: i64, color: u32) {
    if (0..i64::from(FB_WIDTH)).contains(&x) && (0..i64::from(FB_HEIGHT)).contains(&y) {
        let offset = (y * i64::from(FB_WIDTH) + x) * 4;
        let addr = FB_BASE.wrapping_add(offset as u32);
        mem.write32(addr, color);
    }
}

/// One triangle edge with the frozen top-left fill rule.
struct Edge {
    ax: i64,
    ay: i64,
    dx: i64,
    dy: i64,
    top_left: bool,
}

impl Edge {
    fn new(ax: i64, ay: i64, bx: i64, by: i64) -> Self {
        let dx = bx - ax;
        let dy = by - ay;
        Self {
            ax,
            ay,
            dx,
            dy,
            // With the winding normalized to a positive cross product, a top edge is horizontal
            // and points right (interior below); a left edge points up (interior to the right).
            top_left: (dy == 0 && dx > 0) || dy < 0,
        }
    }

    fn eval(&self, x: i64, y: i64) -> i64 {
        self.dx * (y - self.ay) - self.dy * (x - self.ax)
    }

    fn covers(&self, x: i64, y: i64) -> bool {
        let value = self.eval(x, y);
        if self.top_left { value >= 0 } else { value > 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEM_SIZE: u32 = FB_BASE + FB_SIZE;
    const RING: u32 = 0x0000_2000;

    struct TestMem {
        ram: Vec<u8>,
        vram: Vec<u8>,
    }

    impl TestMem {
        fn new() -> Self {
            Self {
                ram: vec![0; FB_BASE as usize],
                vram: vec![0; FB_SIZE as usize],
            }
        }

        fn load(&mut self, addr: u32, bytes: &[u8]) {
            let start = addr as usize;
            self.ram[start..start + bytes.len()].copy_from_slice(bytes);
        }

        fn load_word(&mut self, addr: u32, value: u32) {
            self.load(addr, &value.to_le_bytes());
        }

        fn pixel(&self, x: u32, y: u32) -> u32 {
            let offset = ((y * FB_WIDTH + x) * 4) as usize;
            let bytes = &self.vram[offset..offset + 4];
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        }

        fn fill_vram(&mut self, value: u32) {
            for chunk in self.vram.chunks_exact_mut(4) {
                chunk.copy_from_slice(&value.to_le_bytes());
            }
        }

        fn count_color(&self, color: u32) -> usize {
            (0..FB_HEIGHT)
                .flat_map(|y| (0..FB_WIDTH).map(move |x| (x, y)))
                .filter(|&(x, y)| self.pixel(x, y) == color)
                .count()
        }
    }

    impl Memory for TestMem {
        fn size(&self) -> u32 {
            MEM_SIZE
        }

        fn read8(&self, addr: u32) -> Option<u8> {
            if addr < FB_BASE {
                self.ram.get(addr as usize).copied()
            } else {
                self.vram.get(addr.wrapping_sub(FB_BASE) as usize).copied()
            }
        }

        fn read16(&self, addr: u32) -> Option<u16> {
            Some(u16::from_le_bytes([
                self.read8(addr)?,
                self.read8(addr.checked_add(1)?)?,
            ]))
        }

        fn read32(&self, addr: u32) -> Option<u32> {
            Some(u32::from_le_bytes([
                self.read8(addr)?,
                self.read8(addr.checked_add(1)?)?,
                self.read8(addr.checked_add(2)?)?,
                self.read8(addr.checked_add(3)?)?,
            ]))
        }

        fn write8(&mut self, addr: u32, value: u8) -> bool {
            if addr < FB_BASE {
                match self.ram.get_mut(addr as usize) {
                    Some(slot) => {
                        *slot = value;
                        true
                    }
                    None => false,
                }
            } else {
                match self.vram.get_mut(addr.wrapping_sub(FB_BASE) as usize) {
                    Some(slot) => {
                        *slot = value;
                        true
                    }
                    None => false,
                }
            }
        }

        fn write16(&mut self, addr: u32, value: u16) -> bool {
            let bytes = value.to_le_bytes();
            self.write8(addr, bytes[0]) && self.write8(addr.wrapping_add(1), bytes[1])
        }

        fn write32(&mut self, addr: u32, value: u32) -> bool {
            let bytes = value.to_le_bytes();
            self.write8(addr, bytes[0])
                && self.write8(addr.wrapping_add(1), bytes[1])
                && self.write8(addr.wrapping_add(2), bytes[2])
                && self.write8(addr.wrapping_add(3), bytes[3])
        }
    }

    fn record(op: u32, a: u32, b: u32, c: u32, d: u32) -> [u32; 8] {
        [op, a, b, c, d, 0, 0, 0]
    }

    fn publish(mem: &mut TestMem, index: u32, ring_size: u32, words: [u32; 8]) {
        let slot = index & (ring_size - 1);
        let base = RING + slot * RECORD_BYTES;
        for (i, word) in words.iter().enumerate() {
            mem.load_word(base + (i as u32) * 4, *word);
        }
    }

    fn gpu_with_ring(size: u32) -> Gpu {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + RING_BASE, RING);
        gpu.write32(GPU_BASE + RING_SIZE, size);
        gpu
    }

    fn submit(gpu: &mut Gpu, mem: &mut TestMem) {
        gpu.write32(GPU_BASE + SUBMIT, 1);
        gpu.process_pending(mem);
    }

    #[test]
    fn status_is_idle_ready() {
        let mut gpu = Gpu::new();
        assert_eq!(gpu.read32(GPU_BASE + STATUS), 0x4);
        assert_eq!(gpu.read8(GPU_BASE + STATUS), 0x4);
        assert!(!gpu.submit_pending());
        assert_eq!(gpu.frame_count(), 0);
    }

    #[test]
    fn vram_exposes_little_endian_rgba_bytes() {
        let mut vram = Vram::new();
        assert_eq!(vram.pixels().len(), FB_SIZE as usize);
        assert!(vram.pixels().iter().all(|&byte| byte == 0));
        vram.write32(FB_BASE, 0x1122_3344);
        assert_eq!(&vram.pixels()[0..4], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(vram.read32(FB_BASE), 0x1122_3344);
        vram.write8(FB_BASE + 1, 0xAB);
        assert_eq!(vram.read8(FB_BASE + 1), 0xAB);
        let mut cloned = vram.clone_device();
        assert_eq!(cloned.read32(FB_BASE), 0x1122_AB44);
    }

    #[test]
    fn read_only_registers_ignore_writes() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + STATUS, 0xFFFF_FFFF);
        gpu.write32(GPU_BASE + IRQ_ACK, 1);
        gpu.write32(GPU_BASE + CMD_TAIL, 7);
        gpu.write32(GPU_BASE + FB_WIDTH_REG, 1);
        gpu.write32(GPU_BASE + FB_HEIGHT_REG, 1);
        gpu.write32(GPU_BASE + FRAME_COUNT, 9);
        assert_eq!(gpu.read32(GPU_BASE + STATUS), 0x4);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 0);
        assert_eq!(gpu.read32(GPU_BASE + FB_WIDTH_REG), FB_WIDTH);
        assert_eq!(gpu.read32(GPU_BASE + FB_HEIGHT_REG), FB_HEIGHT);
        assert_eq!(gpu.read32(GPU_BASE + FRAME_COUNT), 0);
        assert!(!gpu.submit_pending());
    }

    #[test]
    fn ring_base_requires_four_byte_alignment() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + RING_BASE, 0x2002);
        assert_eq!(gpu.read32(GPU_BASE + RING_BASE), 0);
        gpu.write32(GPU_BASE + RING_BASE, 0x2000);
        assert_eq!(gpu.read32(GPU_BASE + RING_BASE), 0x2000);
        gpu.write8(GPU_BASE + RING_BASE, 0xFE);
        assert_eq!(
            gpu.read32(GPU_BASE + RING_BASE),
            0x2000,
            "misaligned byte write ignored"
        );
    }

    #[test]
    fn ring_size_is_a_validated_power_of_two() {
        let mut gpu = Gpu::new();
        for invalid in [0, 3, 5, 257, 512, 0x8000_0000] {
            gpu.write32(GPU_BASE + RING_SIZE, invalid);
            assert_eq!(gpu.read32(GPU_BASE + RING_SIZE), 0, "accepted {invalid:#x}");
        }
        for valid in [1, 2, 4, 8, 16, 256] {
            gpu.write32(GPU_BASE + RING_SIZE, valid);
            assert_eq!(gpu.read32(GPU_BASE + RING_SIZE), valid);
        }
    }

    #[test]
    fn head_is_read_write_tail_is_gpu_owned() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + CMD_HEAD, 9);
        assert_eq!(gpu.read32(GPU_BASE + CMD_HEAD), 9);
        gpu.write32(GPU_BASE + CMD_TAIL, 4);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 0);
    }

    #[test]
    fn byte_and_halfword_register_access_addresses_the_register_word() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + CMD_HEAD, 0x1234_5678);
        for (i, expected) in [0x78u8, 0x56, 0x34, 0x12].into_iter().enumerate() {
            assert_eq!(gpu.read8(GPU_BASE + CMD_HEAD + i as u32), expected);
        }
        gpu.write8(GPU_BASE + CMD_HEAD, 0xAA);
        assert_eq!(gpu.read32(GPU_BASE + CMD_HEAD), 0x1234_56AA);
        gpu.write16(GPU_BASE + CMD_HEAD + 2, 0xBEEF);
        assert_eq!(gpu.read32(GPU_BASE + CMD_HEAD), 0xBEEF_56AA);
        assert_eq!(gpu.read16(GPU_BASE + CMD_HEAD + 2), 0xBEEF);
    }

    #[test]
    fn unknown_control_offsets_read_zero_and_ignore_writes() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + 0x28, 1);
        gpu.write32(GPU_BASE + 0x0FF0, 1);
        assert_eq!(gpu.read32(GPU_BASE + 0x28), 0);
        assert_eq!(gpu.read32(GPU_BASE + 0x0FF0), 0);
    }

    #[test]
    fn submit_is_consumed_once_and_idempotent() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(1);
        publish(&mut mem, 0, 1, record(6, 0, 0, 0, 0));
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        gpu.write32(GPU_BASE + SUBMIT, 0);
        assert!(!gpu.submit_pending(), "zero SUBMIT is ignored");
        gpu.write32(GPU_BASE + SUBMIT, 1);
        assert!(gpu.submit_pending());
        assert_eq!(gpu.frame_count(), 0, "MMIO write must not execute");
        gpu.process_pending(&mut mem);
        assert!(!gpu.submit_pending());
        assert_eq!(gpu.frame_count(), 1);
        gpu.process_pending(&mut mem);
        assert_eq!(
            gpu.frame_count(),
            1,
            "second process without SUBMIT is a no-op"
        );
    }

    #[test]
    fn frame_count_increments_per_present() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(4);
        for index in 0..3 {
            publish(&mut mem, index, 4, record(6, 0, 0, 0, 0));
        }
        gpu.write32(GPU_BASE + CMD_HEAD, 3);
        submit(&mut gpu, &mut mem);
        assert_eq!(gpu.frame_count(), 3);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 3);
    }

    #[test]
    fn ring_wraparound_executes_only_the_last_ring_size_entries() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(4);
        for index in 0..6 {
            publish(&mut mem, index, 4, record(6, 0, 0, 0, 0));
        }
        gpu.write32(GPU_BASE + CMD_HEAD, 6);
        submit(&mut gpu, &mut mem);
        assert_eq!(gpu.frame_count(), 4, "indices 2..6 only");
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 6);
    }

    #[test]
    fn reserved_ops_complete_without_effect() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(2);
        publish(&mut mem, 0, 2, record(7, 1, 2, 3, 4));
        publish(&mut mem, 1, 2, record(255, 0, 0, 0, 0));
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 2);
        assert_eq!(gpu.frame_count(), 0);
    }

    #[test]
    fn zero_ring_size_consumes_submit_without_work() {
        let mut mem = TestMem::new();
        let mut gpu = Gpu::new(); // RING_SIZE reset value 0: no entries execute.
        gpu.write32(GPU_BASE + CMD_HEAD, 5);
        gpu.write32(GPU_BASE + SUBMIT, 1);
        gpu.process_pending(&mut mem);
        assert!(!gpu.submit_pending());
        assert_eq!(gpu.frame_count(), 0);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 0);
    }

    #[test]
    fn unreadable_record_stops_with_tail_on_its_index() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(1);
        // Only the first 16 of the record's 32 bytes are inside memory.
        let base = MEM_SIZE - 16;
        gpu.write32(GPU_BASE + RING_BASE, base);
        for (i, word) in record(6, 0, 0, 0, 0).iter().take(4).enumerate() {
            assert!(mem.write32(base + i as u32 * 4, *word));
        }
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);
        assert!(!gpu.submit_pending());
        assert_eq!(gpu.frame_count(), 0, "nothing was executed");
        assert_eq!(
            gpu.read32(GPU_BASE + CMD_TAIL),
            0,
            "tail stays on the unread record"
        );
    }

    #[test]
    fn fill_draws_a_clipped_rect() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(2);
        publish(
            &mut mem,
            0,
            2,
            record(1, (1 << 16) | 1, (2 << 16) | 2, 0x1122_3344, 0),
        );
        publish(
            &mut mem,
            1,
            2,
            record(1, (479 << 16) | 639, (5 << 16) | 5, 0x5566_7788, 0),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);

        for y in 1..3 {
            for x in 1..3 {
                assert_eq!(mem.pixel(x, y), 0x1122_3344);
            }
        }
        assert_eq!(mem.pixel(0, 1), 0);
        assert_eq!(mem.pixel(1, 0), 0);
        assert_eq!(mem.pixel(639, 479), 0x5566_7788);
        assert_eq!(mem.count_color(0x1122_3344), 4);
        assert_eq!(mem.count_color(0x5566_7788), 1);
    }

    #[test]
    fn line_is_inclusive_bresenham_and_clipped() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(4);
        publish(&mut mem, 0, 4, record(2, 0, 3, 0x0000_00FF, 0)); // (0,0)-(3,0)
        publish(
            &mut mem,
            1,
            4,
            record(2, (1 << 16) | 1, (3 << 16) | 3, 0x0000_FF00, 0),
        ); // diagonal
        publish(&mut mem, 2, 4, record(2, 639, 645, 0x00FF_0000, 0));
        gpu.write32(GPU_BASE + CMD_HEAD, 3);
        submit(&mut gpu, &mut mem);

        for x in 0..4 {
            assert_eq!(mem.pixel(x, 0), 0x0000_00FF);
        }
        assert_eq!(mem.count_color(0x0000_00FF), 4);
        for (x, y) in [(1, 1), (2, 2), (3, 3)] {
            assert_eq!(mem.pixel(x, y), 0x0000_FF00);
        }
        assert_eq!(mem.count_color(0x0000_FF00), 3);
        assert_eq!(mem.pixel(639, 0), 0x00FF_0000);
        assert_eq!(mem.count_color(0x00FF_0000), 1);
    }

    #[test]
    fn triangle_accepts_both_windings_and_clips() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(2);
        // (0,0), (4,0), (0,4) covers x + y < 4 (top-left edge included), both windings.
        publish(&mut mem, 0, 2, record(3, 0, 4, 4 << 16, 0x0000_00AA));
        publish(&mut mem, 1, 2, record(3, 0, 4 << 16, 4, 0x0000_00AA));
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);

        let expected = [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (0, 1),
            (1, 1),
            (2, 1),
            (0, 2),
            (1, 2),
            (0, 3),
        ];
        assert_eq!(mem.count_color(0x0000_00AA), expected.len());
        for (x, y) in expected {
            assert_eq!(mem.pixel(x, y), 0x0000_00AA, "missing ({x},{y})");
        }
        assert_eq!(mem.pixel(4, 0), 0);
        assert_eq!(mem.pixel(0, 4), 0);
    }

    #[test]
    fn triangle_is_clipped_to_the_framebuffer() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(1);
        // (635,0), (645,0), (635,10) clipped to x = 635..639.
        publish(
            &mut mem,
            0,
            1,
            record(3, 635, 645, (10 << 16) | 635, 0x00AA_0000),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);

        assert_eq!(mem.count_color(0x00AA_0000), 40);
        for y in 0..FB_HEIGHT {
            assert_eq!(mem.pixel(634, y), 0, "wrote left of the clipped bbox");
        }
        assert_eq!(mem.pixel(635, 10), 0);
    }

    #[test]
    fn triangle_shared_edge_is_covered_exactly_once() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(2);
        // Square (0,0)..(4,4) split on the diagonal into two triangles.
        publish(&mut mem, 0, 2, record(3, 0, 4, (4 << 16) | 4, 0x0000_0011));
        publish(
            &mut mem,
            1,
            2,
            record(3, 0, (4 << 16) | 4, 4 << 16, 0x0000_0022),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);

        let first = mem.count_color(0x0000_0011);
        let second = mem.count_color(0x0000_0022);
        assert_eq!(first + second, 16, "partition, no double coverage");
        assert_eq!(first, 10);
        assert_eq!(second, 6);
        assert_eq!(
            mem.count_color(0),
            FB_WIDTH as usize * FB_HEIGHT as usize - 16
        );
    }

    #[test]
    fn sprite_copies_color_keyed_and_opaque() {
        let mut mem = TestMem::new();
        let source = 0x0000_1000;
        let words = [0x1122_3344, 0x5566_7788, 0xFF00_FF00, 0xDEAD_BEEF];
        for (i, word) in words.iter().enumerate() {
            mem.load_word(source + i as u32 * 4, *word);
        }
        let mut gpu = gpu_with_ring(2);
        publish(
            &mut mem,
            0,
            2,
            record(4, source, 0, (2 << 16) | 2, 0xDEAD_BEEF),
        );
        publish(
            &mut mem,
            1,
            2,
            record(4, source, 0, (2 << 16) | 2, KEY_OPAQUE),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);

        // Second, opaque pass covers all four pixels.
        assert_eq!(mem.pixel(0, 0), 0x1122_3344);
        assert_eq!(mem.pixel(1, 0), 0x5566_7788);
        assert_eq!(mem.pixel(0, 1), 0xFF00_FF00);
        assert_eq!(mem.pixel(1, 1), 0xDEAD_BEEF);
    }

    #[test]
    fn sprite_skips_key_and_out_of_range_source_is_a_noop() {
        let mut mem = TestMem::new();
        let source = 0x0000_1000;
        mem.load_word(source, 0x1122_3344);
        mem.load_word(source + 4, 0xDEAD_BEEF);
        let mut gpu = gpu_with_ring(2);
        publish(
            &mut mem,
            0,
            2,
            record(4, source, 0, (1 << 16) | 2, 0xDEAD_BEEF),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);

        assert_eq!(mem.pixel(0, 0), 0x1122_3344);
        assert_eq!(mem.pixel(0, 1), 0);

        // Source range crossing the end of memory: whole operation is a no-op.
        mem.fill_vram(0x0102_0304);
        let bad_source = MEM_SIZE - 8;
        publish(
            &mut mem,
            1,
            2,
            record(4, bad_source, 0, (2 << 16) | 2, KEY_OPAQUE),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);
        assert_eq!(mem.pixel(0, 0), 0x0102_0304);
        assert_eq!(mem.pixel(1, 1), 0x0102_0304);
    }

    #[test]
    fn sprite_clips_to_the_framebuffer() {
        let mut mem = TestMem::new();
        let source = 0x0000_1000;
        mem.load_word(source, 0x1122_3344);
        mem.load_word(source + 4, 0x5566_7788);
        let mut gpu = gpu_with_ring(1);
        publish(
            &mut mem,
            0,
            1,
            record(4, source, (479 << 16) | 639, (1 << 16) | 2, KEY_OPAQUE),
        );
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);

        assert_eq!(mem.pixel(639, 479), 0x1122_3344);
        assert_eq!(mem.count_color(0x5566_7788), 0);
    }

    fn spark_bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    fn ins(op: u32, rd: u32, ra: u32, rb: u32, imm: u32) -> u32 {
        (op << 26) | ((rd & 31) << 21) | ((ra & 31) << 16) | ((rb & 31) << 11) | (imm & 0x7FF)
    }

    fn movi(rd: u32, imm: u32) -> u32 {
        ins(1, rd, 0, 0, imm)
    }

    fn write_program(gpu: &mut Gpu, slot: u32, words: &[u32]) {
        let bytes = spark_bytes(words);
        gpu.write32(GPU_BASE + PROG_SEL, slot);
        gpu.write32(GPU_BASE + SPARK_LEN, bytes.len() as u32);
        for (i, byte) in bytes.iter().enumerate() {
            gpu.write32(GPU_BASE + SPARK_ADDR, i as u32);
            gpu.write8(GPU_BASE + SPARK_DATA, *byte);
        }
    }

    fn shade_pixels(
        mut gpu: Gpu,
        mut mem: TestMem,
        rect: u32,
        size: u32,
        uniforms: [u32; 4],
    ) -> TestMem {
        let mut words = record(5, 0, rect, size, uniforms[0]);
        words[5] = uniforms[1];
        words[6] = uniforms[2];
        words[7] = uniforms[3];
        publish(&mut mem, 0, 1, words);
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);
        mem
    }

    #[test]
    fn shade_runs_a_program_per_pixel_with_registers_and_uniforms() {
        let mut gpu = gpu_with_ring(1);
        // r28 = x, r29 = u0, r30 = h, then PACK r31.
        write_program(
            &mut gpu,
            0,
            &[
                ins(2, 28, 0, 0, 0),
                ins(2, 29, 4, 0, 0),
                ins(2, 30, 3, 0, 0),
                ins(16, 31, 0, 0, 0),
            ],
        );
        let mem = shade_pixels(gpu, TestMem::new(), 0, (1 << 16) | 4, [0x8000, 0, 0, 0]);

        let expected = [0xFFFF_8000, 0xFFFF_80FF, 0xFFFF_80FF, 0xFFFF_80FF];
        for (x, color) in expected.into_iter().enumerate() {
            assert_eq!(mem.pixel(x as u32, 0), color, "pixel {x}");
        }
        assert_eq!(mem.pixel(4, 0), 0);
    }

    #[test]
    fn shade_clips_the_rect_and_uses_unclipped_w_h() {
        let mut gpu = gpu_with_ring(1);
        // r31 = r2 + r3 = (w << 16) + (h << 16), exposing the raw size inputs.
        write_program(&mut gpu, 0, &[ins(2, 31, 2, 0, 0), ins(3, 31, 31, 3, 0)]);
        // 4×4 rect with only its top-left 2×2 corner inside the framebuffer.
        let mem = shade_pixels(
            gpu,
            TestMem::new(),
            (478 << 16) | 638,
            (4 << 16) | 4,
            [0; 4],
        );
        // Unclipped w = h = 4 -> (4 << 16) + (4 << 16); a clipped size would be 2.
        for (x, y) in [(638, 478), (639, 478), (638, 479), (639, 479)] {
            assert_eq!(mem.pixel(x, y), 0x0008_0000, "({x},{y})");
        }
        assert_eq!(mem.count_color(0x0008_0000), 4);
        assert_eq!(mem.pixel(637, 478), 0);
        assert_eq!(mem.pixel(638, 477), 0);
    }

    #[test]
    fn shade_len_zero_and_bad_slot_are_noops() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(2);
        // Slot 0 has no program (LEN stays 0).
        publish(&mut mem, 0, 2, record(5, 0, 0, (1 << 16) | 1, 0xFFFF_FFFF));
        // Slot 7 is out of range.
        publish(&mut mem, 1, 2, record(5, 7, 0, (1 << 16) | 1, 0xFFFF_FFFF));
        gpu.write32(GPU_BASE + CMD_HEAD, 2);
        submit(&mut gpu, &mut mem);
        assert_eq!(gpu.read32(GPU_BASE + CMD_TAIL), 2);
        assert_eq!(mem.count_color(0xFFFF_FFFF), 0);
    }

    #[test]
    fn spark_window_registers_are_validated() {
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + PROG_SEL, 3);
        assert_eq!(gpu.read32(GPU_BASE + PROG_SEL), 3);
        gpu.write32(GPU_BASE + PROG_SEL, 4);
        assert_eq!(gpu.read32(GPU_BASE + PROG_SEL), 3);

        gpu.write32(GPU_BASE + SPARK_ADDR, 4095);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_ADDR), 4095);
        gpu.write32(GPU_BASE + SPARK_ADDR, 4096);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_ADDR), 4095);

        gpu.write32(GPU_BASE + SPARK_LEN, 4096);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_LEN), 4096);
        gpu.write32(GPU_BASE + SPARK_LEN, 0);
        gpu.write32(GPU_BASE + SPARK_LEN, 4097);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_LEN), 4096);

        assert_eq!(gpu.read32(GPU_BASE + EXEC_NOTE), 0);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_DATA), 0);
    }

    #[test]
    fn spark_data_writes_do_not_auto_increment_and_wide_writes_extend() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(1);
        let word = movi(31, 64); // 0x0001_0000
        // 32-bit wide write of the whole instruction at ADDR = 0.
        gpu.write32(GPU_BASE + PROG_SEL, 0);
        gpu.write32(GPU_BASE + SPARK_ADDR, 0);
        gpu.write32(GPU_BASE + SPARK_DATA, word);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_ADDR), 0);
        gpu.write32(GPU_BASE + SPARK_LEN, 4);
        publish(&mut mem, 0, 1, record(5, 0, 0, (1 << 16) | 1, 0));
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);
        assert_eq!(mem.pixel(0, 0), 0x0001_0000);

        // Two 16-bit halves land in the same order.
        let mut gpu = gpu_with_ring(1);
        gpu.write32(GPU_BASE + PROG_SEL, 1);
        gpu.write32(GPU_BASE + SPARK_ADDR, 0);
        gpu.write16(GPU_BASE + SPARK_DATA, word as u16);
        gpu.write32(GPU_BASE + SPARK_ADDR, 2);
        gpu.write16(GPU_BASE + SPARK_DATA, (word >> 16) as u16);
        gpu.write32(GPU_BASE + SPARK_LEN, 4);
        let mut mem = TestMem::new();
        publish(&mut mem, 0, 1, record(5, 1, 0, (1 << 16) | 1, 0));
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        submit(&mut gpu, &mut mem);
        assert_eq!(mem.pixel(0, 0), 0x0001_0000);

        // A wide write leaving the slot is dropped; the byte at the edge still works.
        let mut gpu = Gpu::new();
        gpu.write32(GPU_BASE + SPARK_ADDR, 4095);
        gpu.write8(GPU_BASE + SPARK_DATA, 0xAB);
        gpu.write16(GPU_BASE + SPARK_DATA, 0x1234);
        assert_eq!(gpu.read32(GPU_BASE + SPARK_ADDR), 4095);
    }

    #[test]
    fn full_shader_program_produces_an_exact_pixel_vector() {
        let mut gpu = gpu_with_ring(1);
        // A 4-pixel row: r = x, g = 0.5 + 0 (u0), b = 0, then PACK.
        write_program(
            &mut gpu,
            0,
            &[
                ins(2, 28, 0, 0, 0),
                movi(29, 32),
                movi(30, 0),
                ins(16, 31, 0, 0, 0),
            ],
        );
        let mem = shade_pixels(gpu, TestMem::new(), 0, (1 << 16) | 4, [0; 4]);
        let expected = [0xFF00_8000, 0xFF00_80FF, 0xFF00_80FF, 0xFF00_80FF];
        for (x, color) in expected.into_iter().enumerate() {
            assert_eq!(mem.pixel(x as u32, 0), color, "pixel {x}");
        }
    }

    #[test]
    fn two_runs_are_byte_identical() {
        let run = || {
            let mut mem = TestMem::new();
            let mut gpu = gpu_with_ring(4);
            publish(
                &mut mem,
                0,
                4,
                record(1, 0, (200 << 16) | 300, 0x1234_5678, 0),
            );
            publish(
                &mut mem,
                1,
                4,
                record(2, 0, (199 << 16) | 299, 0x00FF_00FF, 0),
            );
            publish(
                &mut mem,
                2,
                4,
                record(3, 0, 100 << 16, (100 << 16) | 100, 0x0F0F_0F0F),
            );
            publish(&mut mem, 3, 4, record(6, 0, 0, 0, 0));
            gpu.write32(GPU_BASE + CMD_HEAD, 4);
            submit(&mut gpu, &mut mem);
            (mem.vram, gpu.frame_count(), gpu.read32(GPU_BASE + CMD_TAIL))
        };
        let (first, frames_a, tail_a) = run();
        let (second, frames_b, tail_b) = run();
        assert_eq!(first, second);
        assert_eq!(frames_a, frames_b);
        assert_eq!(tail_a, tail_b);
    }

    #[test]
    fn clone_device_carries_full_state() {
        let mut mem = TestMem::new();
        let mut gpu = gpu_with_ring(1);
        gpu.write32(GPU_BASE + PROG_SEL, 2);
        gpu.write32(GPU_BASE + SPARK_LEN, 4);
        gpu.write32(GPU_BASE + CMD_HEAD, 1);
        gpu.write32(GPU_BASE + SUBMIT, 1);

        let mut cloned: Box<dyn Device> = gpu.clone_device();
        let cloned_gpu = cloned.as_any_mut().downcast_mut::<Gpu>().unwrap();
        assert!(cloned_gpu.submit_pending());
        assert_eq!(cloned_gpu.read32(GPU_BASE + PROG_SEL), 2);
        assert_eq!(cloned_gpu.read32(GPU_BASE + SPARK_LEN), 4);
        publish(&mut mem, 0, 1, record(6, 0, 0, 0, 0));
        cloned_gpu.process_pending(&mut mem);
        assert_eq!(cloned_gpu.frame_count(), 1);
        assert_eq!(gpu.frame_count(), 0);
        assert!(gpu.submit_pending());
    }
}
