use std::env;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::Duration;

/// Configuration for the port scanner.
struct Config {
    /// The IP address to scan.
    dest_address: IpAddr,

    /// The low port to scan.
    low_port: u16,

    /// The high port to scan.
    high_port: u16,

    /// The local IP address to bind to.
    local_addr: IpAddr,

    /// The timeout when trying to recieve a response from a port.
    timeout: Duration,
}

impl Config {
    fn new(timeout_secs: u64) -> Result<Self, &'static str> {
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

        let timeout = Duration::from_secs(timeout_secs);

        Ok(Self {
            dest_address: address,
            low_port,
            high_port,
            local_addr,
            timeout,
        })
    }
}

fn main() -> Result<(), &'static str> {
    let config = Config::new(1)?;

    // Create a local UDP socket to send and recieve from.
    // We also set a timeout for recieving messages to not block indefinately
    let socket = UdpSocket::bind((config.local_addr, 0)).map_err(|_| "Failed to bind socket")?;
    let _ = socket
        .set_read_timeout(Some(config.timeout))
        .map_err(|_| "Failed to set read timeout")?;

    // Probably overkill to use a hash set, but it's easier to use
    let mut open_ports = std::collections::HashSet::new();

    println!(
        "Scanning ports at {} from {} to {}",
        config.dest_address, config.low_port, config.high_port
    );

    // Loop through port range and probe each port
    for port in config.low_port..=config.high_port {
        let socket_addr = SocketAddr::new(config.dest_address, port);
        for _ in 0..10 {
            let _ = socket.send_to("probe".as_bytes(), socket_addr);
        }
    }

    println!("Finished initial probe");
    println!("Listening for responses...");

    // Loop until we don't recieve any more responses
    // Save port numbers of responses meant for us
    loop {
        match socket.recv_from(&mut []) {
            Ok((_, addr)) if addr.ip() == config.dest_address => {
                open_ports.insert(addr.port());
            }
            Ok(_) => continue, // Unrelated address
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(_) => continue, // Unrelated errors
        }
    }

    println!("\nTotal open ports: {}", open_ports.len());
    for port in &open_ports {
        println!("Port {} is open.", port);
    }

    Ok(())
}
