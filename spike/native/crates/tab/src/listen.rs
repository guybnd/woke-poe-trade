//! `--listen`, `--listen=host`, `--listen=:port`, `--listen=host:port`. The
//! host is this computer's own address or name to listen on; `0.0.0.0` is all
//! of them. Without one it's this computer only, as in today's app.
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs, UdpSocket};

#[derive(Clone, Debug, PartialEq)]
pub struct Listen { pub ip: IpAddr, pub port: u16, /** What was named, when it isn't an address. */ pub name: Option<String> }

impl Listen {
    /// None: not asked for. An error is in the player's words.
    pub fn of(args: &[String]) -> Option<Result<Listen, String>> {
        let arg = args.iter().find(|a| *a == "--listen" || a.starts_with("--listen="))?;
        Some(Listen::read(arg.strip_prefix("--listen").and_then(|a| a.strip_prefix('=')).unwrap_or("")))
    }
    fn read(text: &str) -> Result<Listen, String> {
        let bad = || format!("--listen={text} isn't an address of this computer.");
        // [::1]:8585, or only the address.
        let (host, port) = match text.strip_prefix('[') {
            Some(rest) => { let (host, port) = rest.split_once(']').ok_or_else(bad)?; (host, port.strip_prefix(':').unwrap_or(port)) }
            None => text.split_once(':').unwrap_or((text, "")),
        };
        let port = if port.is_empty() { super::PORT } else { port.parse().ok().filter(|p| *p != 0).ok_or_else(bad)? };
        if host.is_empty() { return Ok(Listen { ip: Ipv4Addr::LOCALHOST.into(), port, name: None }) }
        if let Ok(ip) = host.parse() { return Ok(Listen { ip, port, name: None }) }
        if !host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.') { return Err(bad()) }
        let found: Vec<IpAddr> = (host, port).to_socket_addrs().map_err(|_| bad())?.map(|a| a.ip()).collect();
        let ip = found.iter().find(|ip| ip.is_ipv4()).or(found.first()).copied().ok_or_else(bad)?;
        Ok(Listen { ip, port, name: Some(host.to_ascii_lowercase()) })
    }
}
/// As an address has it.
pub(crate) fn host(ip: IpAddr) -> String { match ip { IpAddr::V4(ip) => ip.to_string(), IpAddr::V6(ip) => format!("[{ip}]") } }
/// This computer's address on its network. Nothing is sent for it.
/// `listens`: of the same kind, since on Windows `[::]` doesn't hear the older one.
pub(crate) fn own_address(listens: IpAddr) -> Option<IpAddr> {
    let s = UdpSocket::bind((listens, 0)).ok()?;
    // Addresses for examples, that lead nowhere (RFC 5737, RFC 3849).
    s.connect(if listens.is_ipv4() { ("192.0.2.1", 9) } else { ("2001:db8::1", 9) }).ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_unspecified())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(a: &str) -> Option<Result<Listen, String>> { Listen::of(&["--log".into(), a.into()]) }
    #[test]
    fn every_way_to_write_it() {
        let ok = |ip: &str, port| Some(Ok(Listen { ip: ip.parse().unwrap(), port, name: None }));
        assert_eq!(read("--listener"), None);
        assert_eq!(read("--listen"), ok("127.0.0.1", 8585));
        assert_eq!(read("--listen="), ok("127.0.0.1", 8585));
        assert_eq!(read("--listen=:9000"), ok("127.0.0.1", 9000));
        assert_eq!(read("--listen=0.0.0.0"), ok("0.0.0.0", 8585));
        assert_eq!(read("--listen=192.168.1.5:81"), ok("192.168.1.5", 81));
        assert_eq!(read("--listen=[::1]:81"), ok("::1", 81));
        assert_eq!(read("--listen=[::]"), ok("::", 8585));
        assert_eq!(read("--listen=LocalHost:81"), Some(Ok(Listen { ip: Ipv4Addr::LOCALHOST.into(), port: 81, name: Some("localhost".into()) })));
        for bad in ["--listen=:http", "--listen=:0", "--listen=:70000", "--listen=a b", "--listen=[::1", "--listen=http://x"] { assert!(matches!(read(bad), Some(Err(_))), "{bad}") }
    }
}
