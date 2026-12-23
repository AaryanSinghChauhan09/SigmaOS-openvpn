# SigmaOS-openvpn

> SigmaOS OpenVPN CLI — thin front-end over the `SigmaOS-openvpn` library

Manages OpenVPN tunnels for SigmaOS: connect/disconnect, profile and key
management, status reporting.

## Details

- **Kind:** binary + library (`SigmaOS-openvpn`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml` (`status: consolidated`)
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-openvpn <connect|connect-file|disconnect|status|version>
sigmaos-openvpn profiles / keys
sigmaos-openvpn --help
```

## See Also

- [SigmaOS-wireguard](https://github.com/AaryanSinghChauhan09/SigmaOS-wireguard)
- [SigmaOS-tailscale](https://github.com/AaryanSinghChauhan09/SigmaOS-tailscale)
- [SigmaOS-vpn-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-vpn-manager) —
  fleet VPN skill domain
