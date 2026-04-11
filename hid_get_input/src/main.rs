use std::env;
use std::fs::OpenOptions;
use std::io;
use std::mem::size_of;
use std::os::fd::AsRawFd;

#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
struct HidrawDevInfo {
    bustype: u32,
    vendor: i16,
    product: i16,
}

// asm-generic ioctl encoding
const IOC_NRBITS: u32 = 8;
const IOC_TYPEBITS: u32 = 8;
const IOC_SIZEBITS: u32 = 14;

const IOC_NRSHIFT: u32 = 0;
const IOC_TYPESHIFT: u32 = IOC_NRSHIFT + IOC_NRBITS;
const IOC_SIZESHIFT: u32 = IOC_TYPESHIFT + IOC_TYPEBITS;
const IOC_DIRSHIFT: u32 = IOC_SIZESHIFT + IOC_SIZEBITS;

const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

const HID_IOC_TYPE: u8 = b'H';

fn ioc(dir: u32, ty: u8, nr: u8, size: usize) -> libc::c_ulong {
    ((dir << IOC_DIRSHIFT)
        | ((ty as u32) << IOC_TYPESHIFT)
        | ((nr as u32) << IOC_NRSHIFT)
        | ((size as u32) << IOC_SIZESHIFT)) as libc::c_ulong
}

fn ior<T>(ty: u8, nr: u8) -> libc::c_ulong {
    ioc(IOC_READ, ty, nr, size_of::<T>())
}

fn ioc_rw(ty: u8, nr: u8, len: usize) -> libc::c_ulong {
    ioc(IOC_READ | IOC_WRITE, ty, nr, len)
}

fn hidiocgrawinfo() -> libc::c_ulong {
    ior::<HidrawDevInfo>(HID_IOC_TYPE, 0x03)
}

fn hidiocginput(len: usize) -> libc::c_ulong {
    ioc_rw(HID_IOC_TYPE, 0x0A, len)
}

fn dump_hex(buf: &[u8]) {
    for (i, b) in buf.iter().enumerate() {
        if i != 0 {
            print!(" ");
        }
        print!("{:02x}", b);
    }
    println!();
}

fn main() -> io::Result<()> {
    let path = env::args().nth(1).unwrap_or_else(|| "/dev/hidraw0".to_string());
    let report_id: u8 = env::args()
        .nth(2)
        .and_then(|s| s.parse::<u8>().ok())
        .unwrap_or(1);
    let len: usize = env::args()
        .nth(3)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(5);

    println!("device    : {}", path);
    println!("report_id : {}", report_id);
    println!("buf len   : {}", len);

    let file = OpenOptions::new().read(true).write(true).open(&path)?;
    let fd = file.as_raw_fd();

    let mut info = HidrawDevInfo::default();
    let rc = unsafe { libc::ioctl(fd, hidiocgrawinfo(), &mut info) };
    if rc < 0 {
        eprintln!("HIDIOCGRAWINFO failed: {}", io::Error::last_os_error());
    } else {
        println!(
            "raw info  : bustype={} vendor=0x{:04x} product=0x{:04x}",
            info.bustype,
            info.vendor as u16,
            info.product as u16
        );
    }

    let mut buf = vec![0u8; len];
    buf[0] = report_id;

    let rc = unsafe { libc::ioctl(fd, hidiocginput(len), buf.as_mut_ptr()) };
    if rc < 0 {
        eprintln!("HIDIOCGINPUT failed: {}", io::Error::last_os_error());
        return Ok(());
    }

    println!("HIDIOCGINPUT returned: {}", rc);

    let used = if rc as usize <= buf.len() { rc as usize } else { buf.len() };
    print!("data      : ");
    dump_hex(&buf[..used]);

    Ok(())
}
