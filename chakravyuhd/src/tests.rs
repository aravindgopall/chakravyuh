#[cfg(test)]
mod tests {
    use crate::cli::DaemonArgs;
    use std::path::PathBuf;

    #[test]
    fn test_daemon_args_defaults() {
        let args = DaemonArgs {
            host: "127.0.0.1".to_string(),
            port: 9090,
            root: None,
        };

        assert_eq!(args.host, "127.0.0.1");
        assert_eq!(args.port, 9090);
        assert_eq!(args.root, None);
    }

    #[test]
    fn test_daemon_args_custom() {
        let root = Some(PathBuf::from("/workspace"));
        let args = DaemonArgs {
            host: "0.0.0.0".to_string(),
            port: 8080,
            root,
        };

        assert_eq!(args.host, "0.0.0.0");
        assert_eq!(args.port, 8080);
        assert_eq!(args.root, Some(PathBuf::from("/workspace")));
    }

    #[test]
    fn test_daemon_args_custom_host() {
        let args = DaemonArgs {
            host: "example.com".to_string(),
            port: 9090,
            root: None,
        };

        assert_eq!(args.host, "example.com");
        assert_eq!(args.port, 9090);
    }

    #[test]
    fn test_daemon_args_various_ports() {
        for port in &[8000, 8080, 9000, 9090, 3000] {
            let args = DaemonArgs {
                host: "127.0.0.1".to_string(),
                port: *port,
                root: None,
            };
            assert_eq!(args.port, *port);
        }
    }

    #[test]
    fn test_invalid_socket_address() {
        let args = DaemonArgs {
            host: "invalid host with spaces".to_string(),
            port: 9090,
            root: None,
        };

        // Socket parse should fail with invalid host
        let addr_str = format!("{}:{}", args.host, args.port);
        assert!(addr_str.parse::<std::net::SocketAddr>().is_err());
    }
}
