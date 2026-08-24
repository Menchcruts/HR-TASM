use core::fmt::NumBuffer;
use std::env;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::Duration;

fn main() -> Result<(), &'static str> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: ./scanner <IP address> <low port> <high port>");
        return Err("Invalid number of arguments");
    }

    let address: IpAddr = args[1].parse().map_err(|_| "Invalid IP address")?;
    let low_port: u16 = args[2].parse().map_err(|_| "Invalid low port")?;
    let high_port: u16 = args[3].parse().map_err(|_| "Invalid high port")?;

    let local_addr = if address.is_ipv4() {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V6(Ipv6Addr::UNSPECIFIED)
    };

    println!(
        "Scanning ports at {} from {} to {}",
        address, low_port, high_port
    );

    let mut num_buffer = NumBuffer::new();
    let mut buf = [0u8; 2048];

    let timeout = Duration::from_secs(1);

    let socket = UdpSocket::bind((local_addr, 0)).map_err(|_| "Failed to bind socket")?;
    let _ = socket
        .set_read_timeout(Some(timeout))
        .map_err(|_| "Failed to set read timeout")?;

    let mut open_ports = std::collections::HashSet::new();

    for port in low_port..=high_port {
        let socket_addr = SocketAddr::new(address, port);
        let msg = port.format_into(&mut num_buffer);
        for _ in 0..10 {
            let _ = socket.send_to(msg.as_bytes(), socket_addr);
        }
    }

    println!("Finished initial probe");
    println!("Listening for responses...");

    while let Ok((_, addr)) = socket.recv_from(&mut buf) {
        if addr.ip() == address {
            open_ports.insert(addr.port());
        }
    }

    println!("\nTotal open ports: {}", open_ports.len());
    for port in &open_ports {
        println!("Port {} is open.", port);
    }

    Ok(())
}
