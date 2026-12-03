//! Polls `getifaddrs` instead of subscribing to rtnetlink: one libc call every ten seconds
//! replaces the netlink protocol stack. Interfaces present at creation are reported at once;
//! later changes surface on the next poll.
use crate::{IfEvent, IpNet, Ipv4Net, Ipv6Net};
use fnv::FnvHashSet;
use futures::stream::{FusedStream, Stream};
use if_addrs::IfAddr;
use std::collections::VecDeque;
use std::io::Result;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_secs(10);

#[cfg(feature = "tokio")]
pub mod tokio {
    //! An interface watcher driven by a tokio timer.

    /// Watches for interface changes.
    pub type IfWatcher = super::IfWatcher;
}

/// Watches for interface changes.
#[derive(Debug)]
pub struct IfWatcher {
    addrs: FnvHashSet<IpNet>,
    queue: VecDeque<IfEvent>,
    // Created on first poll: `new` may run outside a tokio runtime, `poll_if_event` never does.
    ticker: Option<::tokio::time::Interval>,
}

impl IfWatcher {
    /// Create a watcher.
    pub fn new() -> Result<Self> {
        let mut watcher = Self {
            addrs: Default::default(),
            queue: Default::default(),
            ticker: None,
        };
        watcher.resync()?;
        Ok(watcher)
    }

    fn resync(&mut self) -> Result<()> {
        let now: FnvHashSet<IpNet> = if_addrs::get_if_addrs()?
            .into_iter()
            .map(|i| ifaddr_to_ipnet(i.addr))
            .collect();
        for gone in self.addrs.difference(&now) {
            self.queue.push_back(IfEvent::Down(*gone));
        }
        for new in now.difference(&self.addrs) {
            self.queue.push_back(IfEvent::Up(*new));
        }
        self.addrs = now;
        Ok(())
    }

    /// Iterate over current networks.
    pub fn iter(&self) -> impl Iterator<Item = &IpNet> {
        self.addrs.iter()
    }

    /// Poll for an address change event.
    pub fn poll_if_event(&mut self, cx: &mut Context) -> Poll<Result<IfEvent>> {
        loop {
            if let Some(event) = self.queue.pop_front() {
                return Poll::Ready(Ok(event));
            }
            let ticker = self.ticker.get_or_insert_with(|| {
                let start = ::tokio::time::Instant::now() + POLL_INTERVAL;
                ::tokio::time::interval_at(start, POLL_INTERVAL)
            });
            if ticker.poll_tick(cx).is_pending() {
                return Poll::Pending;
            }
            self.resync()?;
        }
    }
}

fn ifaddr_to_ipnet(addr: IfAddr) -> IpNet {
    match addr {
        IfAddr::V4(ip) => {
            let prefix_len = (!u32::from_be_bytes(ip.netmask.octets())).leading_zeros();
            IpNet::V4(Ipv4Net::new(ip.ip, prefix_len as u8).expect("netmask has at most 32 bits"))
        }
        IfAddr::V6(ip) => {
            let prefix_len = (!u128::from_be_bytes(ip.netmask.octets())).leading_zeros();
            IpNet::V6(Ipv6Net::new(ip.ip, prefix_len as u8).expect("netmask has at most 128 bits"))
        }
    }
}

impl Stream for IfWatcher {
    type Item = Result<IfEvent>;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::into_inner(self).poll_if_event(cx).map(Some)
    }
}

impl FusedStream for IfWatcher {
    fn is_terminated(&self) -> bool {
        false
    }
}
