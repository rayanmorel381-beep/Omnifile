#![cfg_attr(doctest, doc = include_str!("../tests/examples.md"))]

pub mod api;
pub(crate) mod core;

pub mod cao;
#[cfg(omni_code)]
pub(crate) mod code;
pub mod desktop;
#[cfg(feature = "project")]
pub mod mao;
pub mod media;
pub mod mesh;
#[cfg(any(
    feature = "arp",
    feature = "dns",
    feature = "har",
    feature = "http",
    feature = "icmp",
    feature = "ipv4",
    feature = "ipv6",
    feature = "netflow",
    feature = "pcap",
    feature = "pcapng",
    feature = "tcp",
    feature = "udp",
    feature = "websocket"
))]
pub mod network;
