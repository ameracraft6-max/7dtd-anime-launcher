use crate::launcher::types::ServerStatus;
use chrono::Local;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

fn read_cstring(buf: &[u8], idx: &mut usize) {
    while *idx < buf.len() && buf[*idx] != 0 {
        *idx += 1;
    }
    if *idx < buf.len() {
        *idx += 1;
    }
}

pub fn query_status(ip: &str, port: u16) -> ServerStatus {
    let target = format!("{ip}:{port}");
    let now = Local::now().to_rfc3339();

    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            return ServerStatus {
                online: false,
                ping_ms: None,
                players_online: None,
                players_max: None,
                last_checked: now,
                error: Some(format!("UDP bind error: {e}")),
            };
        }
    };

    let _ = socket.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = socket.set_write_timeout(Some(Duration::from_secs(3)));

    let mut query = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x54];
    query.extend_from_slice(b"Source Engine Query\0");

    let start = Instant::now();
    if let Err(e) = socket.send_to(&query, &target) {
        return ServerStatus {
            online: false,
            ping_ms: None,
            players_online: None,
            players_max: None,
            last_checked: now,
            error: Some(format!("UDP send error: {e}")),
        };
    }

    let mut buf = [0_u8; 1400];
    match socket.recv_from(&mut buf) {
        Ok((len, _)) => {
            let ping = start.elapsed().as_millis();
            let slice = &buf[..len];

            if len > 6 && slice[4] == 0x49 {
                let mut i = 6; // protocol byte after header+type
                read_cstring(slice, &mut i); // server name
                read_cstring(slice, &mut i); // map
                read_cstring(slice, &mut i); // folder
                read_cstring(slice, &mut i); // game

                if i + 4 <= slice.len() {
                    i += 2; // app id
                    let players_online = slice.get(i).copied();
                    let players_max = slice.get(i + 1).copied();

                    return ServerStatus {
                        online: true,
                        ping_ms: Some(ping),
                        players_online,
                        players_max,
                        last_checked: now,
                        error: None,
                    };
                }
            }

            ServerStatus {
                online: true,
                ping_ms: Some(ping),
                players_online: None,
                players_max: None,
                last_checked: now,
                error: Some("Server responded, but player stats are unavailable".to_string()),
            }
        }
        Err(e) => ServerStatus {
            online: false,
            ping_ms: None,
            players_online: None,
            players_max: None,
            last_checked: now,
            error: Some(format!("Server timeout/unreachable: {e}")),
        },
    }
}
