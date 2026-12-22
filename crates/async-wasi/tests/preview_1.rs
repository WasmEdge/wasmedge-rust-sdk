//! Calls the WASI functions as a guest does, with arguments that a guest picks.

use async_wasi::{
    snapshots::{
        common::{
            error::Errno,
            memory::{Memory, WasmPtr},
            net::{async_tokio::AsyncWasiSocket, WasiSocketState},
            types::*,
            vfs::{
                impls::{MemoryDir, MemoryFile},
                virtual_sys::{DiskFileSys, WasiVirtualSys},
                FileType, Filestat, WasiFile, WasiNode,
            },
        },
        preview_1::{async_poll::poll_oneoff, async_socket::*, *},
    },
    WasiCtx,
};
use bytemuck::{AnyBitPattern, NoUninit, Zeroable};
use std::{
    io::{ErrorKind, IoSlice, IoSliceMut},
    net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    time::{Duration, Instant, SystemTime},
};

/// The linear memory of the guest.
struct GuestMemory(Vec<u64>);

impl GuestMemory {
    fn new() -> Self {
        Self(vec![0; 8192])
    }
}

impl Memory for GuestMemory {
    fn get_data<T: AnyBitPattern>(&self, offset: WasmPtr<T>) -> Result<&T, Errno> {
        Ok(&self.get_slice(offset, 1)?[0])
    }

    fn get_slice<T: AnyBitPattern>(&self, offset: WasmPtr<T>, len: usize) -> Result<&[T], Errno> {
        bytemuck::cast_slice::<u64, u8>(&self.0)
            .get(offset.0..offset.0 + len * std::mem::size_of::<T>())
            .and_then(|bytes| bytemuck::try_cast_slice(bytes).ok())
            .ok_or(Errno::__WASI_ERRNO_FAULT)
    }

    fn get_iovec(
        &self,
        iovec_ptr: WasmPtr<__wasi_ciovec_t>,
        iovec_len: __wasi_size_t,
    ) -> Result<Vec<IoSlice<'_>>, Errno> {
        self.get_slice(iovec_ptr, iovec_len as usize)?
            .iter()
            .map(|iov| {
                self.get_slice(WasmPtr::from(iov.buf as usize), iov.buf_len as usize)
                    .map(IoSlice::new)
            })
            .collect()
    }

    fn mut_data<T: AnyBitPattern + NoUninit>(
        &mut self,
        offset: WasmPtr<T>,
    ) -> Result<&mut T, Errno> {
        Ok(&mut self.mut_slice(offset, 1)?[0])
    }

    fn mut_slice<T: AnyBitPattern + NoUninit>(
        &mut self,
        offset: WasmPtr<T>,
        len: usize,
    ) -> Result<&mut [T], Errno> {
        bytemuck::cast_slice_mut::<u64, u8>(&mut self.0)
            .get_mut(offset.0..offset.0 + len * std::mem::size_of::<T>())
            .and_then(|bytes| bytemuck::try_cast_slice_mut(bytes).ok())
            .ok_or(Errno::__WASI_ERRNO_FAULT)
    }

    fn mut_iovec(
        &mut self,
        iovec_ptr: WasmPtr<__wasi_iovec_t>,
        iovec_len: __wasi_size_t,
    ) -> Result<Vec<IoSliceMut<'_>>, Errno> {
        assert_eq!(iovec_len, 1, "the tests read into one buffer");
        let iov = *self.get_data(iovec_ptr)?;
        let buf = self.mut_slice(WasmPtr::from(iov.buf as usize), iov.buf_len as usize)?;
        Ok(vec![IoSliceMut::new(buf)])
    }

    fn write_data<T: NoUninit>(&mut self, offset: WasmPtr<T>, data: T) -> Result<(), Errno> {
        self.mut_slice(WasmPtr::from(offset.0), std::mem::size_of::<T>())?
            .copy_from_slice(bytemuck::bytes_of(&data));
        Ok(())
    }
}

/// A host directory that is mounted at `/`, as descriptor 3, and deleted at the end of the test.
struct HostDir(std::path::PathBuf);

impl HostDir {
    fn mount(ctx: &mut WasiCtx, name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("async-wasi-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        ctx.mount_file_sys("/", Box::new(DiskFileSys::new(dir.clone()).unwrap()));
        Self(dir)
    }
}

impl Drop for HostDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const DIR: i32 = 3;

/// Mounts an empty directory in memory at `/`, as descriptor 3.
fn mount_memory(ctx: &mut WasiCtx) {
    ctx.mount_file_sys(
        "/",
        Box::new(WasiVirtualSys::<MemoryDir, MemoryFile>::new()),
    );
}

#[test]
fn path_rename_checks_the_descriptors() {
    let mut ctx = WasiCtx::new();
    let dir = HostDir::mount(&mut ctx, "rename");
    let mut mem = GuestMemory::new();
    mem.write_data(WasmPtr::from(0), *b"ab").unwrap();
    // a descriptor that was never open, at the end of the table and past it
    for fd in [4, 100, i32::MAX, -1] {
        for (from, to) in [(DIR, fd), (fd, DIR), (fd, fd)] {
            let result = path_rename(&mut ctx, &mem, from, 0.into(), 1, to, 1.into(), 1);
            assert_eq!(result, Err(Errno::__WASI_ERRNO_BADF), "{from} {to}");
        }
    }

    std::fs::write(dir.0.join("a"), "text").unwrap();
    path_rename(&mut ctx, &mem, DIR, 0.into(), 1, DIR, 1.into(), 1).unwrap();
    assert_eq!(std::fs::read_to_string(dir.0.join("b")).unwrap(), "text");
}

#[test]
fn fd_prestat_dir_name_takes_a_longer_buffer() {
    let mut ctx = WasiCtx::new();
    let _dir = HostDir::mount(&mut ctx, "prestat");
    let mut mem = GuestMemory::new();
    for (len, expected) in [
        (0, Err(Errno::__WASI_ERRNO_NAMETOOLONG)),
        (1, Ok(())),
        (4, Ok(())),
        (u32::MAX, Err(Errno::__WASI_ERRNO_FAULT)),
    ] {
        mem.write_data(WasmPtr::from(0), *b"xxxx").unwrap();
        let result = fd_prestat_dir_name(&mut ctx, &mut mem, DIR, 0.into(), len);
        assert_eq!(result, expected, "{len}");
        let written = if result.is_ok() { b"/xxx" } else { b"xxxx" };
        assert_eq!(mem.get_data::<[u8; 4]>(0.into()).unwrap(), written, "{len}");
    }
}

const SOL_SOCKET: u32 = __wasi_sock_opt_level_t::__WASI_SOCK_OPT_LEVEL_SOL_SOCKET;
const RCVTIMEO: u32 = __wasi_sock_opt_so_t::__WASI_SOCK_OPT_SO_RCVTIMEO;
const SNDTIMEO: u32 = __wasi_sock_opt_so_t::__WASI_SOCK_OPT_SO_SNDTIMEO;
const SOCK_DGRAM: u8 = __wasi_sock_type_t::__WASI_SOCK_TYPE_SOCK_DGRAM;

/// Opens an IPv4 socket and binds it to a free port of localhost.
fn bound_socket(ctx: &mut WasiCtx, mem: &mut GuestMemory, type_: u8) -> (i32, SocketAddr) {
    let free = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = free.local_addr().unwrap();
    drop(free);
    let inet4 = __wasi_address_family_t::__WASI_ADDRESS_FAMILY_INET4;
    sock_open(ctx, mem, inet4, type_, 0.into()).unwrap();
    let fd = *mem.get_data::<i32>(0.into()).unwrap();
    let ip = __wasi_address_t {
        buf: 16,
        buf_len: 4,
    };
    mem.write_data(8.into(), ip).unwrap();
    mem.write_data(16.into(), [127_u8, 0, 0, 1]).unwrap();
    sock_bind(ctx, mem, fd, 8.into(), address.port().into()).unwrap();
    (fd, address)
}

fn set_timeout(
    ctx: &mut WasiCtx,
    mem: &mut GuestMemory,
    fd: i32,
    option: u32,
    (tv_sec, tv_usec): (i64, i64),
) -> Result<(), Errno> {
    mem.write_data(0.into(), [tv_sec, tv_usec]).unwrap();
    sock_setsockopt(ctx, mem, fd, SOL_SOCKET, option, 0.into(), 16)
}

/// Receives up to 8 bytes to offset 64.
async fn receive(ctx: &mut WasiCtx, mem: &mut GuestMemory, fd: i32) -> Result<u32, Errno> {
    mem.write_data(0.into(), [64_u32, 8]).unwrap();
    // the address of the sender
    mem.write_data(8.into(), [128_u32, 128]).unwrap();
    let (buf, address, port, len, flags) = (0.into(), 8.into(), 16.into(), 20.into(), 24.into());
    sock_recv_from(ctx, mem, fd, buf, 1, address, 0, port, len, flags).await?;
    Ok(*mem.get_data(len).unwrap())
}

#[tokio::test]
async fn socket_timeouts_are_in_microseconds() {
    let mut ctx = WasiCtx::new();
    let mut mem = GuestMemory::new();
    let (fd, _) = bound_socket(&mut ctx, &mut mem, SOCK_DGRAM);
    set_timeout(&mut ctx, &mut mem, fd, RCVTIMEO, (0, 100_000)).unwrap();
    let start = Instant::now();
    let result = receive(&mut ctx, &mut mem, fd).await;
    assert_eq!(result, Err(Errno::__WASI_ERRNO_AGAIN));
    assert!(
        start.elapsed() >= Duration::from_millis(100),
        "{:?}",
        start.elapsed()
    );

    for option in [RCVTIMEO, SNDTIMEO] {
        set_timeout(&mut ctx, &mut mem, fd, option, (1, 500_000)).unwrap();
        mem.write_data(0.into(), [0_i64; 2]).unwrap();
        mem.write_data(16.into(), 16_u32).unwrap();
        sock_getsockopt(
            &mut ctx,
            &mut mem,
            fd,
            SOL_SOCKET,
            option,
            0.into(),
            16.into(),
        )
        .unwrap();
        assert_eq!(mem.get_data(0.into()), Ok(&[1_i64, 500_000]));
    }
}

#[tokio::test]
async fn socket_timeouts_out_of_range() {
    let mut ctx = WasiCtx::new();
    let mut mem = GuestMemory::new();
    let (fd, _) = bound_socket(&mut ctx, &mut mem, SOCK_DGRAM);
    for option in [RCVTIMEO, SNDTIMEO] {
        for timeval in [
            (-1, 1_000_000_000),
            (0, 1_000_000),
            (0, -1),
            (-1, 0),
            (i64::MIN, i64::MAX),
        ] {
            let result = set_timeout(&mut ctx, &mut mem, fd, option, timeval);
            assert_eq!(result, Err(Errno::__WASI_ERRNO_DOM), "{timeval:?}");
        }
    }
}

#[tokio::test]
async fn a_socket_timeout_does_not_make_the_socket_non_blocking() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = socket.local_addr().unwrap();
    let mut socket = AsyncWasiSocket::from_udpsocket(socket, WasiSocketState::default()).unwrap();
    let timeout = Some(Duration::from_secs(5));
    socket.set_so_recv_timeout(timeout).unwrap();
    socket.set_so_send_timeout(timeout).unwrap();
    socket.set_so_recv_timeout(None).unwrap();
    socket.set_so_send_timeout(None).unwrap();

    // the data comes after the 50 ms that a non-blocking socket waits
    let send = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        sender.send_to(b"data", address).unwrap();
    };
    let mut buf = [0; 8];
    let mut bufs = [IoSliceMut::new(&mut buf)];
    let (received, ()) = tokio::join!(socket.recv(&mut bufs, 0), send);
    assert_eq!(received.unwrap(), (4, false));
    assert!(!socket.get_nonblocking());
}

#[tokio::test]
async fn accept_waits_for_the_receive_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let mut listener =
        AsyncWasiSocket::from_tcplistener(listener, WasiSocketState::default()).unwrap();
    let timeout = Duration::from_millis(100);
    listener.set_so_recv_timeout(Some(timeout)).unwrap();
    let start = Instant::now();
    assert_eq!(
        listener.accept().await.unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    assert!(start.elapsed() >= timeout, "{:?}", start.elapsed());

    listener
        .set_so_recv_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let connect = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        TcpStream::connect(address).unwrap()
    };
    let (accepted, _client) = tokio::join!(listener.accept(), connect);
    accepted.unwrap();
}

#[test]
fn sock_getaddrinfo_checks_the_length_of_the_buffer() {
    let mut ctx = WasiCtx::new();
    let mut mem = GuestMemory::new();
    // the list of the guest leads from the result over the entry and the address to the buffer
    let (res, info, address, buf, node, count) = (0, 8, 40, 64, 80, 96);
    mem.write_data(res.into(), info as u32).unwrap();
    mem.write_data(node.into(), *b"127.0.0.1\0").unwrap();
    for (len, expected) in [
        (0, Err(Errno::__WASI_ERRNO_INVAL)),
        (5, Err(Errno::__WASI_ERRNO_INVAL)),
        (6, Ok(())),
        (8, Ok(())),
    ] {
        let mut entry = addrinfo::WasiAddrinfo::zeroed();
        entry.ai_addr = address as u32;
        mem.write_data(info.into(), entry).unwrap();
        let mut sockaddr = addrinfo::WasiSockaddr::zeroed();
        sockaddr.sa_data = buf as u32;
        sockaddr.sa_data_len = len;
        mem.write_data(address.into(), sockaddr).unwrap();
        mem.write_data(buf.into(), [9_u8; 8]).unwrap();

        let result = addrinfo::sock_getaddrinfo(
            &mut ctx,
            &mut mem,
            node.into(),
            10,
            0.into(),
            0,
            0.into(),
            res.into(),
            1,
            count.into(),
        );
        assert_eq!(result, expected, "{len}");
        // the port, then the address
        let written = if result.is_ok() {
            [0, 0, 127, 0, 0, 1, 9, 9]
        } else {
            [9; 8]
        };
        assert_eq!(mem.get_data::<[u8; 8]>(buf.into()), Ok(&written), "{len}");
    }
}

/// Removes a subdirectory, but not the directory of the descriptor.
fn remove_directories(ctx: &mut WasiCtx) {
    let mut mem = GuestMemory::new();
    mem.write_data(0.into(), *b"a/..").unwrap();
    let mut rmdir = |path: usize, len| path_remove_directory(ctx, &mem, DIR, path.into(), len);
    for (path, len) in [(2, 1), (0, 0)] {
        assert_eq!(
            rmdir(path, len),
            Err(Errno::__WASI_ERRNO_INVAL),
            "{path} {len}"
        );
    }

    path_create_directory(ctx, &mem, DIR, 0.into(), 1).unwrap();
    let mut rmdir = |path: usize, len| path_remove_directory(ctx, &mem, DIR, path.into(), len);
    assert_eq!(rmdir(0, 4), Err(Errno::__WASI_ERRNO_INVAL));
    assert_eq!(rmdir(0, 1), Ok(()));
    assert_eq!(rmdir(0, 1), Err(Errno::__WASI_ERRNO_NOENT));
}

#[test]
fn path_remove_directory_on_disk() {
    let mut ctx = WasiCtx::new();
    let dir = HostDir::mount(&mut ctx, "rmdir");
    remove_directories(&mut ctx);
    assert!(dir.0.is_dir());
}

#[test]
fn path_remove_directory_in_memory() {
    let mut ctx = WasiCtx::new();
    mount_memory(&mut ctx);
    remove_directories(&mut ctx);
}

#[test]
fn a_file_in_memory_that_is_too_large() {
    let mut file = MemoryFile::from(b"text".to_vec());
    let data = [IoSlice::new(b"data")];
    let error = Errno::__WASI_ERRNO_NOSPC;
    for position in [u64::MAX, i64::MAX as u64] {
        assert_eq!(file.fd_pwrite(&data, position), Err(error), "{position}");
        file.fd_seek(position as i64, __wasi_whence_t::__WASI_WHENCE_SET)
            .unwrap();
        assert_eq!(file.fd_write(&data), Err(error), "{position}");
        assert_eq!(file.fd_filestat_get().unwrap().size, 4);
    }

    assert_eq!(file.fd_pwrite(&data, 6), Ok(4));
    file.fd_seek(2, __wasi_whence_t::__WASI_WHENCE_SET).unwrap();
    assert_eq!(file.fd_write(&data), Ok(4));
    let mut buf = [1; 12];
    assert_eq!(file.fd_pread(&mut [IoSliceMut::new(&mut buf)], 0), Ok(10));
    assert_eq!(&buf, b"tedatadata\x01\x01");
}

#[test]
fn a_file_time_before_1970() {
    let time = Some(SystemTime::UNIX_EPOCH - Duration::from_secs(1));
    let stat = __wasi_filestat_t::from(Filestat {
        filetype: FileType::REGULAR_FILE,
        inode: 1,
        nlink: 1,
        size: 0,
        atim: time,
        mtim: time,
        ctim: time,
    });
    assert_eq!((stat.atim, stat.mtim, stat.ctim), (0, 0, 0));
}

/// A `__wasi_subscription_t` for a relative time in nanoseconds.
fn clock(userdata: u64, timeout: u64, precision: u64) -> [u64; 6] {
    let tag = __wasi_eventtype_t::__WASI_EVENTTYPE_CLOCK;
    let id = __wasi_clockid_t::__WASI_CLOCKID_MONOTONIC;
    [userdata, tag.into(), id.into(), timeout, precision, 0]
}

/// Returns the user data, type and error of each event.
async fn poll(
    ctx: &mut WasiCtx,
    mem: &mut GuestMemory,
    subscriptions: &[[u64; 6]],
) -> Vec<(u64, u8, u16)> {
    let (events, count) = (1024, 2048);
    let len = subscriptions.len();
    mem.mut_slice(0.into(), len)
        .unwrap()
        .copy_from_slice(subscriptions);
    // what the guest had there before
    mem.mut_slice(events.into(), 1028).unwrap().fill(0xff_u8);
    poll_oneoff(ctx, mem, 0.into(), events.into(), len as u32, count.into())
        .await
        .unwrap();
    let count = *mem.get_data::<u32>(count.into()).unwrap();
    assert_ne!(count, u32::MAX, "the number of events is missing");
    let events = mem
        .get_slice::<__wasi_event_t>(events.into(), count as usize)
        .unwrap();
    events
        .iter()
        .map(|event| (event.userdata, event.type_, event.error))
        .collect()
}

#[tokio::test]
async fn poll_oneoff_reports_an_elapsed_clock() {
    let mut ctx = WasiCtx::new();
    let mut mem = GuestMemory::new();
    let (fd, address) = bound_socket(&mut ctx, &mut mem, SOCK_DGRAM);
    let tag = __wasi_eventtype_t::__WASI_EVENTTYPE_FD_READ;
    let read = [8, tag.into(), fd as u64, 0, 0, 0];
    for timeout in [1_000_000, 0] {
        let clock = clock(7, timeout, 0);
        let event = (7, __wasi_eventtype_t::__WASI_EVENTTYPE_CLOCK, 0);
        assert_eq!(
            poll(&mut ctx, &mut mem, &[clock]).await,
            [event],
            "{timeout}"
        );
        assert_eq!(
            poll(&mut ctx, &mut mem, &[clock, read]).await,
            [event],
            "{timeout}"
        );
    }

    // a socket that has data comes first
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.send_to(b"data", address).unwrap();
    let events = poll(&mut ctx, &mut mem, &[clock(7, 0, 0), read]).await;
    assert_eq!(events, [(8, tag, 0)]);
}

#[tokio::test]
async fn poll_oneoff_without_subscriptions() {
    let mut ctx = WasiCtx::new();
    assert_eq!(poll(&mut ctx, &mut GuestMemory::new(), &[]).await, []);
}

#[tokio::test]
async fn poll_oneoff_waits_for_the_longest_timeout() {
    let mut ctx = WasiCtx::new();
    let mut mem = GuestMemory::new();
    let clock = [clock(7, u64::MAX, 2)];
    let poll = poll(&mut ctx, &mut mem, &clock);
    let result = tokio::time::timeout(Duration::from_millis(100), poll).await;
    assert!(result.is_err(), "{result:?}");
}
