//! Calls the WASI functions as a guest does, with arguments that a guest picks.

use async_wasi::{
    snapshots::{
        common::{
            error::Errno,
            memory::{Memory, WasmPtr},
            types::*,
        },
        preview_1::{async_poll::poll_oneoff, async_socket::*},
    },
    WasiCtx,
};
use bytemuck::{AnyBitPattern, NoUninit};
use std::{
    io::{IoSlice, IoSliceMut},
    net::{SocketAddr, UdpSocket},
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
