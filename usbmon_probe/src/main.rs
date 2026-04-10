use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::mem::size_of;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct UsbMonPacket48 {
    id: u64,          // 0
    type_: u8,        // 8
    xfer_type: u8,    // 9
    epnum: u8,        // 10
    devnum: u8,       // 11
    busnum: u16,      // 12
    flag_setup: i8,   // 14
    flag_data: i8,    // 15
    ts_sec: i64,      // 16
    ts_usec: i32,     // 24
    status: i32,      // 28
    length: u32,      // 32
    len_cap: u32,     // 36
    setup_or_iso: [u8; 8], // 40..47
}

fn xfer_type_name(v: u8) -> &'static str {
    match v {
        0 => "ISO",
        1 => "INTERRUPT",
        2 => "CONTROL",
        3 => "BULK",
        _ => "UNKNOWN",
    }
}

fn event_type_name(v: u8) -> &'static str {
    match v as char {
        'S' => "SUBMIT",
        'C' => "COMPLETE",
        'E' => "ERROR",
        _ => "OTHER",
    }
}

fn main() -> io::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/usbmon1".to_string());

    println!("opening {}", path);
    println!("packet header size = {}", size_of::<UsbMonPacket48>());

    let mut f = File::open(&path)?;

    loop {
        let mut buf = [0u8; size_of::<UsbMonPacket48>()];
        f.read_exact(&mut buf)?;

        let p = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const UsbMonPacket48) };

        println!(
            "{:>10}.{:06} bus={} dev={} ev={} xfer={} ep=0x{:02x} status={} len={} cap={}",
            p.ts_sec,
            p.ts_usec,
            p.busnum,
            p.devnum,
            event_type_name(p.type_),
            xfer_type_name(p.xfer_type),
            p.epnum,
            p.status,
            p.length,
            p.len_cap
        );
    }
}