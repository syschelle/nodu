#![forbid(unsafe_code)]
//! Platform-independent configuration primitives. No networking or clinical use.

use std::net::IpAddr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Nodu,
    Dimse,
    DimseTls,
    Keycloak,
    Wado,
}

impl Service {
    pub const fn default_port(self) -> u16 {
        match self {
            Self::Dimse => 104,
            Self::DimseTls => 2762,
            _ => 443,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    InvalidHost,
    InvalidPort,
    InvalidAeTitle,
    InvalidPollingInterval,
}

fn parse_port(value: &str) -> Result<u16, ConfigError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ConfigError::InvalidPort);
    }
    value
        .parse::<u16>()
        .ok()
        .filter(|port| *port > 0)
        .ok_or(ConfigError::InvalidPort)
}

fn valid_fqdn(host: &str) -> bool {
    let host = host.strip_suffix('.').unwrap_or(host);
    host.len() <= 253
        && host.contains('.')
        && host.bytes().any(|b| b.is_ascii_alphabetic())
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

impl Endpoint {
    /// Accept an IP or FQDN, optionally followed by a port.
    /// Unbracketed IPv6 is always interpreted as an address without a port.
    pub fn parse(value: &str, service: Service) -> Result<Self, ConfigError> {
        let default = service.default_port();
        let (host, port) = if let Some(rest) = value.strip_prefix('[') {
            let (host, suffix) = rest.split_once(']').ok_or(ConfigError::InvalidHost)?;
            if !matches!(host.parse::<IpAddr>(), Ok(IpAddr::V6(_))) {
                return Err(ConfigError::InvalidHost);
            }
            let port = if suffix.is_empty() {
                default
            } else {
                parse_port(suffix.strip_prefix(':').ok_or(ConfigError::InvalidHost)?)?
            };
            (host, port)
        } else if value.parse::<IpAddr>().is_ok() {
            (value, default)
        } else if let Some((host, port)) = value.split_once(':') {
            (host, parse_port(port)?)
        } else {
            (value, default)
        };
        if host.parse::<IpAddr>().is_err() && !valid_fqdn(host) {
            return Err(ConfigError::InvalidHost);
        }
        Ok(Self { host: host.to_ascii_lowercase(), port })
    }
}

/// Default workstation Calling AET. Reject invalid or overlong names; never truncate.
pub fn calling_aet(hostname: &str) -> Result<String, ConfigError> {
    let short = hostname.split('.').next().unwrap_or_default();
    if short.is_empty() || short.len() > 16 || short.starts_with('-')
        || short.ends_with('-') || !short.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(ConfigError::InvalidAeTitle);
    }
    Ok(short.to_ascii_uppercase())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OperatingMode {
    #[default]
    Viewing,
    Diagnostic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    #[default]
    Info,
    Debug,
    Trace,
}

pub fn validate_polling_minutes(minutes: u32) -> Result<u32, ConfigError> {
    if minutes == 0 { Err(ConfigError::InvalidPollingInterval) } else { Ok(minutes) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_defaults_and_explicit_ports() {
        for (input, service, host, port) in [
            ("nodu.example.org", Service::Nodu, "nodu.example.org", 443),
            ("192.0.2.10", Service::Dimse, "192.0.2.10", 104),
            ("192.0.2.10:11112", Service::Dimse, "192.0.2.10", 11112),
            ("2001:db8::10", Service::Keycloak, "2001:db8::10", 443),
            ("[2001:db8::10]:8443", Service::Wado, "2001:db8::10", 8443),
            ("dicom.example.org", Service::DimseTls, "dicom.example.org", 2762),
        ] {
            assert_eq!(Endpoint::parse(input, service), Ok(Endpoint { host: host.into(), port }));
        }
    }

    #[test]
    fn reject_invalid_endpoints() {
        for value in ["", "https://example.org", "example.org/path", "a@b.org", "example.org?x=1",
            "example.org:0", "example.org:65536", "example.org:", "example.org:+443", "[192.0.2.1]:443",
            "999.999.999.999", "bad..example.org", "-bad.example.org", "localhost", " example.org"] {
            assert!(Endpoint::parse(value, Service::Nodu).is_err(), "{value}");
        }
    }

    #[test]
    fn aet_and_polling() {
        assert_eq!(calling_aet("rad-ct-01.example.org"), Ok("RAD-CT-01".into()));
        assert!(calling_aet("abcdefghijklmnopq").is_err());
        assert!(calling_aet("rad/ct").is_err());
        assert!(validate_polling_minutes(0).is_err());
        assert_eq!(validate_polling_minutes(1), Ok(1));
        assert_eq!(OperatingMode::default(), OperatingMode::Viewing);
        assert_eq!(LogLevel::default(), LogLevel::Info);
    }
}
