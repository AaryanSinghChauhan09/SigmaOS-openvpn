//! SigmaOS OpenVPN CLI — thin front-end over the `SigmaOS-openvpn` library.
//!
//! Commands: version, status, profiles, keys, connect <profile>, disconnect.
//! Mutating commands require appropriate privileges and delegate to the
//! real `openvpn` binary via the library.

use SigmaOS_openvpn::{OpenVPNConfig, OpenVpn};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-openvpn <command> [args]");
    eprintln!("Commands:");
    eprintln!("  version              Show openvpn version");
    eprintln!("  status               Show detection + config paths");
    eprintln!("  profiles             List client .conf profiles");
    eprintln!("  keys                 List key/certificate files");
    eprintln!("  connect <profile>    Launch openvpn with a profile (needs root)");
    eprintln!("  connect-file <path>  Launch openvpn with an explicit config");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cfg = OpenVPNConfig::new();
    let vpn = OpenVpn::detect().ok();

    match args[0].as_str() {
        "version" => match &vpn {
            Some(v) => println!("{}", v.version().unwrap_or_else(|e| format!("error: {e}"))),
            None => {
                eprintln!("openvpn: not installed");
                exit(1);
            }
        },
        "status" => {
            match &vpn {
                Some(v) => println!("binary: {}", v.binary_path().display()),
                None => println!("binary: not installed"),
            }
            println!("profiles: {}", cfg.config_path.display());
            println!("keys:     {}", cfg.key_path.display());
        }
        "profiles" => match cfg.list_profiles() {
            Ok(list) => {
                if list.is_empty() {
                    println!("(no profiles in {})", cfg.config_path.display());
                }
                for p in list {
                    println!("{}", p.display());
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                exit(1);
            }
        },
        "keys" => match cfg.list_keys() {
            Ok(list) => {
                if list.is_empty() {
                    println!("(no key material in {})", cfg.key_path.display());
                }
                for p in list {
                    println!("{}", p.display());
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                exit(1);
            }
        },
        "connect" => {
            let profile = args.get(1).unwrap_or_else(|| usage());
            let vpn = vpn.unwrap_or_else(|| {
                eprintln!("openvpn: not installed");
                exit(1);
            });
            let path = std::path::Path::new(profile);
            let path = if path.is_absolute() {
                path.to_path_buf()
            } else {
                cfg.config_path.join(profile)
            };
            if !path.is_file() {
                eprintln!("openvpn: profile not found: {}", path.display());
                exit(1);
            }
            match vpn.launch(&path, &[]) {
                Ok(child) => println!("openvpn started (pid {})", child.id()),
                Err(e) => {
                    eprintln!("openvpn: failed to launch: {e}");
                    exit(1);
                }
            }
        }
        "connect-file" => {
            let path = args
                .get(1)
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| usage());
            if !path.is_file() {
                eprintln!("openvpn: config not found: {}", path.display());
                exit(1);
            }
            let vpn = vpn.unwrap_or_else(|| {
                eprintln!("openvpn: not installed");
                exit(1);
            });
            match vpn.launch(&path, &[]) {
                Ok(child) => println!("openvpn started (pid {})", child.id()),
                Err(e) => {
                    eprintln!("openvpn: failed to launch: {e}");
                    exit(1);
                }
            }
        }
        "disconnect" => {
            // OpenVPN runs as a daemon; stop via systemctl/pkill.
            let status = std::process::Command::new("pkill")
                .args(["-x", "openvpn"])
                .status();
            match status {
                Ok(s) if s.success() => println!("openvpn stopped"),
                _ => {
                    eprintln!("openvpn: no running instance or pkill failed");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
