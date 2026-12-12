use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use qrcode::QrCode;
use qrcode::render::svg;
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use uuid::Uuid;

use crate::entry::Date;
use crate::storage::{SqliteStorage, SyncApplyStats, SyncPeer, SyncRecord};

pub const DEFAULT_SYNC_PORT: u16 = 48721;
pub const DEFAULT_PAIRING_TTL_SECS: u64 = 120;
pub const MDNS_SERVICE_TYPE: &str = "_journal-sync._tcp.local.";
const MAX_FRAME_BYTES: usize = 32 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const IO_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingInfo {
    pub endpoint: String,
    pub host_id: Uuid,
    pub host_name: String,
    pub token_hex: String,
}

#[derive(Debug, Clone)]
pub struct PairingSession {
    pub info: PairingInfo,
    pub uri: String,
    pub qr_svg: String,
    pub expires_at: Instant,
}

#[derive(Debug, Clone)]
pub enum SyncServerEvent {
    Paired(SyncPeer),
    Synced {
        peer_name: String,
        stats: SyncApplyStats,
        synced_at: Date,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncSessionReport {
    pub peer_name: String,
    pub local_applied: SyncApplyStats,
    pub remote_applied: SyncApplyStats,
    pub synced_at: Date,
}

#[derive(Debug, Clone)]
struct ActivePairingToken {
    key: [u8; 32],
    expires_at: Instant,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum WireFrame {
    PairRequest {
        nonce_hex: String,
        ciphertext_hex: String,
    },
    PairResponse {
        nonce_hex: String,
        ciphertext_hex: String,
    },
    SyncHello {
        peer_id: Uuid,
        client_nonce_hex: String,
    },
    SyncChallenge {
        server_id: Uuid,
        server_challenge_hex: String,
    },
    SyncPush {
        nonce_hex: String,
        ciphertext_hex: String,
    },
    SyncReply {
        nonce_hex: String,
        ciphertext_hex: String,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct PairClientPayload {
    client_id: Uuid,
    client_name: String,
    client_secret_hex: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PairHostPayload {
    host_id: Uuid,
    host_name: String,
    host_secret_hex: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct SyncPushPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<Date>,
    records: Vec<SyncRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SyncReplyPayload {
    server_now: Date,
    records: Vec<SyncRecord>,
    applied_on_server: SyncApplyStats,
}

impl PairingInfo {
    pub fn to_uri(&self) -> String {
        let encoded_name = percent_encode(&self.host_name);
        format!(
            "journal-pair://v1?ep={}&id={}&tok={}&name={}",
            self.endpoint, self.host_id, self.token_hex, encoded_name
        )
    }

    pub fn from_uri(uri: &str) -> Result<Self, String> {
        let trimmed = uri.trim();
        let query = trimmed
            .strip_prefix("journal-pair://v1?")
            .ok_or_else(|| "Invalid pairing URI (expected journal-pair://v1?...)".to_string())?;

        let mut ep = None;
        let mut id = None;
        let mut tok = None;
        let mut name = None;

        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "ep" => ep = Some(v.trim().to_string()),
                    "id" => id = Uuid::parse_str(v.trim()).ok(),
                    "tok" => tok = Some(v.trim().to_ascii_lowercase()),
                    "name" => name = Some(percent_decode(v)),
                    _ => {}
                }
            }
        }

        let endpoint = ep
            .filter(|s| s.contains(':'))
            .ok_or_else(|| "Missing or invalid endpoint (ep) in pairing URI".to_string())?;
        let host_id = id.ok_or_else(|| "Missing or invalid device ID in pairing URI".to_string())?;
        let token_hex = tok
            .filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| "Missing or invalid pairing token in pairing URI".to_string())?;
        let host_name = name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Journal Device".to_string());

        Ok(Self {
            endpoint,
            host_id,
            host_name,
            token_hex,
        })
    }
}

/// Renders a crisp high-contrast SVG QR code (black modules on white quiet zone).
pub fn render_qr_svg(data: &str) -> Result<String, String> {
    let code = QrCode::new(data.as_bytes()).map_err(|e| format!("QR generation failed: {e}"))?;
    let image = code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .dark_color(svg::Color("#111111"))
        .light_color(svg::Color("#FFFFFF"))
        .build();
    Ok(image)
}

/// Detects the active LAN IPv4 address using the OS routing table without sending network traffic.
pub fn detect_local_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("192.0.2.1:80").is_ok() {
            if let Ok(local) = sock.local_addr() {
                if let IpAddr::V4(v4) = local.ip() {
                    if !v4.is_loopback() && !v4.is_unspecified() {
                        return v4.to_string();
                    }
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

/// Returns a clean human-friendly device name for pairing displays.
pub fn default_device_name() -> String {
    if let Ok(name) = std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
    {
        let cleaned = name.trim();
        if !cleaned.is_empty() {
            return format!("Journal ({cleaned})");
        }
    }
    #[cfg(target_os = "windows")]
    {
        "Journal Windows".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        "Journal Linux".to_string()
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        "Journal Device".to_string()
    }
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    OsRng.fill_bytes(&mut buf);
    buf
}

fn decode_key_32(hex_str: &str) -> Result<[u8; 32], String> {
    let raw = hex::decode(hex_str.trim()).map_err(|_| "Invalid hex key".to_string())?;
    let arr: [u8; 32] = raw
        .try_into()
        .map_err(|_| "Key must be exactly 32 bytes".to_string())?;
    Ok(arr)
}

fn derive_shared_key(
    pairing_key: &[u8; 32],
    client_secret: &[u8; 32],
    host_secret: &[u8; 32],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"journal-sync-shared-v1");
    h.update(pairing_key);
    h.update(client_secret);
    h.update(host_secret);
    h.finalize().into()
}

fn derive_session_key(
    shared_key: &[u8; 32],
    client_nonce: &[u8],
    server_challenge: &[u8],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"journal-sync-session-v1");
    h.update(shared_key);
    h.update(client_nonce);
    h.update(server_challenge);
    h.finalize().into()
}

fn aead_encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<(String, String), String> {
    let cipher = ChaCha20Poly1305::new(key.into());
    let nonce_bytes: [u8; 12] = random_bytes();
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|_| "AEAD encryption failed".to_string())?;
    Ok((hex::encode(nonce_bytes), hex::encode(ciphertext)))
}

fn aead_decrypt(key: &[u8; 32], nonce_hex: &str, ciphertext_hex: &str) -> Result<Vec<u8>, String> {
    let nonce_raw = hex::decode(nonce_hex).map_err(|_| "Invalid AEAD nonce hex".to_string())?;
    if nonce_raw.len() != 12 {
        return Err("Invalid AEAD nonce length".to_string());
    }
    let ciphertext =
        hex::decode(ciphertext_hex).map_err(|_| "Invalid AEAD ciphertext hex".to_string())?;
    let cipher = ChaCha20Poly1305::new(key.into());
    cipher
        .decrypt(Nonce::from_slice(&nonce_raw), ciphertext.as_ref())
        .map_err(|_| "Authentication failed (invalid key or tampered payload)".to_string())
}

async fn write_frame(stream: &mut TcpStream, frame: &WireFrame) -> Result<(), String> {
    let payload = serde_json::to_vec(frame).map_err(|e| format!("Serialize error: {e}"))?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err("Frame exceeds maximum allowed size".to_string());
    }
    let len_bytes = (payload.len() as u32).to_be_bytes();
    tokio::time::timeout(IO_TIMEOUT, async {
        stream.write_all(&len_bytes).await?;
        stream.write_all(&payload).await?;
        stream.flush().await
    })
    .await
    .map_err(|_| "Network write timed out".to_string())?
    .map_err(|e| format!("Network write error: {e}"))
}

async fn read_frame(stream: &mut TcpStream) -> Result<WireFrame, String> {
    let mut len_buf = [0u8; 4];
    tokio::time::timeout(IO_TIMEOUT, stream.read_exact(&mut len_buf))
        .await
        .map_err(|_| "Network read timed out".to_string())?
        .map_err(|e| format!("Network read error: {e}"))?;

    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > MAX_FRAME_BYTES {
        return Err(format!("Invalid frame length: {len}"));
    }

    let mut buf = vec![0u8; len];
    tokio::time::timeout(IO_TIMEOUT, stream.read_exact(&mut buf))
        .await
        .map_err(|_| "Network read timed out".to_string())?
        .map_err(|e| format!("Network read error: {e}"))?;

    serde_json::from_slice(&buf).map_err(|e| format!("Invalid protocol frame: {e}"))
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn since_with_skew_margin(last_synced: Option<Date>) -> Option<Date> {
    last_synced.map(|d| Date(d.0 - chrono::Duration::seconds(5)))
}

/// Handle to a running authenticated LAN sync listener.
/// Automatically shuts down when stopped or dropped.
pub struct SyncServerHandle {
    pub bind_addr: SocketAddr,
    pub lan_ip: String,
    pub device_id: Uuid,
    pub device_name: String,
    pairing_slot: Arc<Mutex<Option<ActivePairingToken>>>,
    events: Arc<Mutex<Vec<SyncServerEvent>>>,
    shutdown_tx: watch::Sender<bool>,
    mdns_daemon: Mutex<Option<mdns_sd::ServiceDaemon>>,
}

fn start_mdns_advertisement(
    device_id: Uuid,
    device_name: &str,
    lan_ip: &str,
    port: u16,
) -> Option<mdns_sd::ServiceDaemon> {
    if lan_ip == "127.0.0.1" {
        return None;
    }
    let daemon = mdns_sd::ServiceDaemon::new().ok()?;
    let instance_name = format!("journal-{}", &device_id.simple().to_string()[..12]);
    let host_name = format!("{instance_name}.local.");
    let id_str = device_id.to_string();
    let props = [("id", id_str.as_str()), ("name", device_name)];
    let service = mdns_sd::ServiceInfo::new(
        MDNS_SERVICE_TYPE,
        &instance_name,
        &host_name,
        lan_ip,
        port,
        &props[..],
    )
    .ok()?;
    if daemon.register(service).is_ok() {
        Some(daemon)
    } else {
        let _ = daemon.shutdown();
        None
    }
}

/// Background mDNS watcher that queues `(peer_id, ip:port)` whenever another Journal device
/// appears on the local network — allowing automatic sync without polling.
pub struct MdnsPeerWatcher {
    discovered: Arc<Mutex<Vec<(Uuid, String)>>>,
    daemon: Mutex<Option<mdns_sd::ServiceDaemon>>,
}

impl MdnsPeerWatcher {
    pub fn start(local_device_id: Uuid) -> Option<Self> {
        let daemon = mdns_sd::ServiceDaemon::new().ok()?;
        let receiver = daemon.browse(MDNS_SERVICE_TYPE).ok()?;
        let discovered: Arc<Mutex<Vec<(Uuid, String)>>> = Arc::new(Mutex::new(Vec::new()));
        let queue = Arc::clone(&discovered);

        std::thread::Builder::new()
            .name("journal-mdns-watch".to_string())
            .spawn(move || {
                while let Ok(event) = receiver.recv() {
                    if let mdns_sd::ServiceEvent::ServiceResolved(info) = event {
                        let Some(id_str) = info.get_property_val_str("id") else {
                            continue;
                        };
                        let Ok(peer_id) = Uuid::parse_str(id_str) else {
                            continue;
                        };
                        if peer_id == local_device_id {
                            continue;
                        }
                        if let Some(ip) = info
                            .get_addresses_v4()
                            .into_iter()
                            .find(|a| !a.is_loopback() && !a.is_unspecified())
                        {
                            let ep = format!("{ip}:{}", info.get_port());
                            if let Ok(mut g) = queue.lock() {
                                if !g.iter().any(|(pid, _)| *pid == peer_id) {
                                    g.push((peer_id, ep));
                                }
                            }
                        }
                    }
                }
            })
            .ok()?;

        Some(Self {
            discovered,
            daemon: Mutex::new(Some(daemon)),
        })
    }

    pub fn drain_discovered(&self) -> Vec<(Uuid, String)> {
        if let Ok(mut g) = self.discovered.lock() {
            std::mem::take(&mut *g)
        } else {
            Vec::new()
        }
    }

    pub fn stop(&self) {
        if let Ok(mut g) = self.daemon.lock() {
            if let Some(d) = g.take() {
                let _ = d.shutdown();
            }
        }
    }
}

impl Drop for MdnsPeerWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Best-effort mDNS lookup for a paired device whose LAN IP changed due to DHCP.
pub fn discover_peer_endpoint_mdns(peer_id: Uuid, timeout: Duration) -> Option<String> {
    let daemon = mdns_sd::ServiceDaemon::new().ok()?;
    let receiver = daemon.browse(MDNS_SERVICE_TYPE).ok()?;
    let target_id = peer_id.to_string();
    let deadline = Instant::now() + timeout;
    let mut found = None;

    while Instant::now() < deadline {
        let rem = deadline.saturating_duration_since(Instant::now());
        match receiver.recv_timeout(rem.min(Duration::from_millis(250))) {
            Ok(mdns_sd::ServiceEvent::ServiceResolved(info)) => {
                if info.get_property_val_str("id") == Some(target_id.as_str()) {
                    if let Some(ip) = info
                        .get_addresses_v4()
                        .into_iter()
                        .find(|a| !a.is_loopback() && !a.is_unspecified())
                    {
                        found = Some(format!("{ip}:{}", info.get_port()));
                        break;
                    }
                }
            }
            Ok(_) => {}
            Err(_) => {}
        }
    }

    let _ = daemon.shutdown();
    found
}

impl SyncServerHandle {
    /// Starts the LAN sync TCP listener on `preferred_port` (falling back to an OS ephemeral port).
    pub async fn start(
        storage: SqliteStorage,
        device_name: String,
        preferred_port: Option<u16>,
    ) -> Result<Self, String> {
        let port = preferred_port.unwrap_or(DEFAULT_SYNC_PORT);
        let listener = match TcpListener::bind(("0.0.0.0", port)).await {
            Ok(l) => l,
            Err(_) => TcpListener::bind(("0.0.0.0", 0))
                .await
                .map_err(|e| format!("Failed to bind LAN sync listener: {e}"))?,
        };
        let bind_addr = listener
            .local_addr()
            .map_err(|e| format!("Cannot read bound address: {e}"))?;
        let device_id = storage.device_id()?;
        let lan_ip = detect_local_lan_ip();

        let pairing_slot: Arc<Mutex<Option<ActivePairingToken>>> = Arc::new(Mutex::new(None));
        let events: Arc<Mutex<Vec<SyncServerEvent>>> = Arc::new(Mutex::new(Vec::new()));
        let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

        let slot_bg = Arc::clone(&pairing_slot);
        let events_bg = Arc::clone(&events);
        let name_bg = device_name.clone();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown_rx.changed() => {
                        if *shutdown_rx.borrow() {
                            break;
                        }
                    }
                    accept_res = listener.accept() => {
                        let Ok((stream, remote_addr)) = accept_res else {
                            continue;
                        };
                        let st = storage.clone();
                        let sl = Arc::clone(&slot_bg);
                        let ev = Arc::clone(&events_bg);
                        let dn = name_bg.clone();
                        tokio::spawn(async move {
                            handle_connection(stream, remote_addr, st, device_id, dn, sl, ev).await;
                        });
                    }
                }
            }
        });

        let mdns_daemon = start_mdns_advertisement(
            device_id,
            &device_name,
            &lan_ip,
            bind_addr.port(),
        );

        Ok(Self {
            bind_addr,
            lan_ip,
            device_id,
            device_name,
            pairing_slot,
            events,
            shutdown_tx,
            mdns_daemon: Mutex::new(mdns_daemon),
        })
    }

    pub fn local_endpoint(&self) -> String {
        format!("{}:{}", self.lan_ip, self.bind_addr.port())
    }

    /// Opens a single-use, time-limited pairing window and returns QR SVG + URI.
    pub fn open_pairing_window(&self, ttl_secs: u64) -> Result<PairingSession, String> {
        let key: [u8; 32] = random_bytes();
        let expires_at = Instant::now() + Duration::from_secs(ttl_secs.max(15));
        if let Ok(mut guard) = self.pairing_slot.lock() {
            *guard = Some(ActivePairingToken { key, expires_at });
        }

        let info = PairingInfo {
            endpoint: self.local_endpoint(),
            host_id: self.device_id,
            host_name: self.device_name.clone(),
            token_hex: hex::encode(key),
        };
        let uri = info.to_uri();
        let qr_svg = render_qr_svg(&uri)?;

        Ok(PairingSession {
            info,
            uri,
            qr_svg,
            expires_at,
        })
    }

    /// Immediately revokes any active pairing window.
    pub fn close_pairing_window(&self) {
        if let Ok(mut guard) = self.pairing_slot.lock() {
            *guard = None;
        }
    }

    /// Drains queued events emitted by incoming pairing or sync connections.
    pub fn drain_events(&self) -> Vec<SyncServerEvent> {
        if let Ok(mut guard) = self.events.lock() {
            std::mem::take(&mut *guard)
        } else {
            Vec::new()
        }
    }

    pub fn stop(&self) {
        self.close_pairing_window();
        let _ = self.shutdown_tx.send(true);
        if let Ok(mut guard) = self.mdns_daemon.lock() {
            if let Some(daemon) = guard.take() {
                let _ = daemon.shutdown();
            }
        }
    }
}

impl Drop for SyncServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

impl std::fmt::Debug for SyncServerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncServerHandle")
            .field("endpoint", &self.local_endpoint())
            .field("device_id", &self.device_id)
            .finish()
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    remote_addr: SocketAddr,
    storage: SqliteStorage,
    host_id: Uuid,
    host_name: String,
    pairing_slot: Arc<Mutex<Option<ActivePairingToken>>>,
    events: Arc<Mutex<Vec<SyncServerEvent>>>,
) {
    let first = match read_frame(&mut stream).await {
        Ok(f) => f,
        Err(_) => return,
    };

    match first {
        WireFrame::PairRequest {
            nonce_hex,
            ciphertext_hex,
        } => {
            // Atomically validate and consume the single-use pairing token.
            let active_key = {
                let mut guard = match pairing_slot.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                match guard.as_ref() {
                    Some(tok) if Instant::now() <= tok.expires_at => {
                        let k = tok.key;
                        *guard = None;
                        Some(k)
                    }
                    _ => {
                        *guard = None;
                        None
                    }
                }
            };

            let Some(pairing_key) = active_key else {
                let _ = write_frame(
                    &mut stream,
                    &WireFrame::Error {
                        message: "Pairing window is closed or expired".to_string(),
                    },
                )
                .await;
                return;
            };

            let plaintext = match aead_decrypt(&pairing_key, &nonce_hex, &ciphertext_hex) {
                Ok(pt) => pt,
                Err(_) => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Invalid pairing token".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            let req: PairClientPayload = match serde_json::from_slice(&plaintext) {
                Ok(p) => p,
                Err(_) => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Malformed pairing payload".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            let client_secret = match decode_key_32(&req.client_secret_hex) {
                Ok(s) => s,
                Err(e) => {
                    let _ = write_frame(&mut stream, &WireFrame::Error { message: e }).await;
                    return;
                }
            };

            let host_secret: [u8; 32] = random_bytes();
            let shared_key = derive_shared_key(&pairing_key, &client_secret, &host_secret);

            let reply = PairHostPayload {
                host_id,
                host_name,
                host_secret_hex: hex::encode(host_secret),
            };
            let reply_bytes = match serde_json::to_vec(&reply) {
                Ok(b) => b,
                Err(_) => return,
            };
            let Ok((r_nonce, r_ct)) = aead_encrypt(&pairing_key, &reply_bytes) else {
                return;
            };

            let peer = SyncPeer {
                peer_id: req.client_id,
                device_name: req.client_name,
                shared_key_hex: hex::encode(shared_key),
                last_endpoint: Some(remote_addr.ip().to_string()),
                paired_at: Date::now(),
                last_synced_at: None,
            };

            if storage.upsert_peer(&peer).is_err() {
                let _ = write_frame(
                    &mut stream,
                    &WireFrame::Error {
                        message: "Failed to persist paired peer".to_string(),
                    },
                )
                .await;
                return;
            }

            if write_frame(
                &mut stream,
                &WireFrame::PairResponse {
                    nonce_hex: r_nonce,
                    ciphertext_hex: r_ct,
                },
            )
            .await
            .is_ok()
            {
                if let Ok(mut ev) = events.lock() {
                    ev.push(SyncServerEvent::Paired(peer));
                }
            }
        }
        WireFrame::SyncHello {
            peer_id,
            client_nonce_hex,
        } => {
            let client_nonce = match hex::decode(&client_nonce_hex) {
                Ok(b) if b.len() == 12 => b,
                _ => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Invalid client nonce".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            let peer = match storage
                .list_peers()
                .ok()
                .and_then(|list| list.into_iter().find(|p| p.peer_id == peer_id))
            {
                Some(p) => p,
                None => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Unauthorized peer".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            let Ok(shared_key) = decode_key_32(&peer.shared_key_hex) else {
                return;
            };

            let server_challenge: [u8; 16] = random_bytes();
            if write_frame(
                &mut stream,
                &WireFrame::SyncChallenge {
                    server_id: host_id,
                    server_challenge_hex: hex::encode(server_challenge),
                },
            )
            .await
            .is_err()
            {
                return;
            }

            let push = match read_frame(&mut stream).await {
                Ok(WireFrame::SyncPush {
                    nonce_hex,
                    ciphertext_hex,
                }) => (nonce_hex, ciphertext_hex),
                _ => return,
            };

            let session_key = derive_session_key(&shared_key, &client_nonce, &server_challenge);
            let plaintext = match aead_decrypt(&session_key, &push.0, &push.1) {
                Ok(pt) => pt,
                Err(_) => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Unauthorized (AEAD verification failed)".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            let payload: SyncPushPayload = match serde_json::from_slice(&plaintext) {
                Ok(p) => p,
                Err(_) => {
                    let _ = write_frame(
                        &mut stream,
                        &WireFrame::Error {
                            message: "Malformed sync payload".to_string(),
                        },
                    )
                    .await;
                    return;
                }
            };

            // Export server delta BEFORE applying incoming records so we send our local state cleanly
            let server_records = match storage.export_sync_records_since(payload.since) {
                Ok(r) => r,
                Err(e) => {
                    let _ = write_frame(&mut stream, &WireFrame::Error { message: e }).await;
                    return;
                }
            };

            let applied_on_server = match storage.apply_sync_records_for_peer(
                payload.records,
                &peer.device_name,
                peer.last_synced_at,
            ) {
                Ok(s) => s,
                Err(e) => {
                    let _ = write_frame(&mut stream, &WireFrame::Error { message: e }).await;
                    return;
                }
            };

            let server_now = Date::now();
            let _ = storage.touch_peer_sync(peer.peer_id, server_now, None);

            let reply = SyncReplyPayload {
                server_now,
                records: server_records,
                applied_on_server: applied_on_server.clone(),
            };
            let Ok(reply_bytes) = serde_json::to_vec(&reply) else {
                return;
            };
            let Ok((r_nonce, r_ct)) = aead_encrypt(&session_key, &reply_bytes) else {
                return;
            };

            if write_frame(
                &mut stream,
                &WireFrame::SyncReply {
                    nonce_hex: r_nonce,
                    ciphertext_hex: r_ct,
                },
            )
            .await
            .is_ok()
            {
                if let Ok(mut ev) = events.lock() {
                    ev.push(SyncServerEvent::Synced {
                        peer_name: peer.device_name,
                        stats: applied_on_server,
                        synced_at: server_now,
                    });
                }
            }
        }
        _ => {
            let _ = write_frame(
                &mut stream,
                &WireFrame::Error {
                    message: "Unexpected protocol frame".to_string(),
                },
            )
            .await;
        }
    }
}

/// Client-side pairing: connects to host from a scanned/pasted QR URI, performs authenticated
/// encrypted key exchange, and persists the trusted peer in `sync_peers`.
pub async fn pair_with_uri(
    storage: &SqliteStorage,
    local_device_name: &str,
    uri: &str,
) -> Result<SyncPeer, String> {
    let info = PairingInfo::from_uri(uri)?;
    let pairing_key = decode_key_32(&info.token_hex)?;
    let client_id = storage.device_id()?;
    if client_id == info.host_id {
        return Err("Cannot pair a device with itself".to_string());
    }

    let mut stream = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(&info.endpoint))
        .await
        .map_err(|_| {
            format!(
                "Connection to {} timed out (check Wi-Fi and firewall port {})",
                info.endpoint,
                info.endpoint.split(':').nth(1).unwrap_or("48721")
            )
        })?
        .map_err(|e| format!("Could not connect to {}: {e}", info.endpoint))?;

    let client_secret: [u8; 32] = random_bytes();
    let req = PairClientPayload {
        client_id,
        client_name: local_device_name.to_string(),
        client_secret_hex: hex::encode(client_secret),
    };
    let req_bytes = serde_json::to_vec(&req).map_err(|e| format!("Serialize error: {e}"))?;
    let (nonce_hex, ciphertext_hex) = aead_encrypt(&pairing_key, &req_bytes)?;

    write_frame(
        &mut stream,
        &WireFrame::PairRequest {
            nonce_hex,
            ciphertext_hex,
        },
    )
    .await?;

    match read_frame(&mut stream).await? {
        WireFrame::PairResponse {
            nonce_hex,
            ciphertext_hex,
        } => {
            let pt = aead_decrypt(&pairing_key, &nonce_hex, &ciphertext_hex)?;
            let host_reply: PairHostPayload = serde_json::from_slice(&pt)
                .map_err(|e| format!("Malformed host pairing reply: {e}"))?;

            if host_reply.host_id != info.host_id {
                return Err("Host device ID mismatch during pairing".to_string());
            }

            let host_secret = decode_key_32(&host_reply.host_secret_hex)?;
            let shared_key = derive_shared_key(&pairing_key, &client_secret, &host_secret);

            let peer = SyncPeer {
                peer_id: host_reply.host_id,
                device_name: host_reply.host_name,
                shared_key_hex: hex::encode(shared_key),
                last_endpoint: Some(info.endpoint),
                paired_at: Date::now(),
                last_synced_at: None,
            };

            storage.upsert_peer(&peer)?;
            Ok(peer)
        }
        WireFrame::Error { message } => Err(format!("Pairing rejected by host: {message}")),
        _ => Err("Unexpected response from host during pairing".to_string()),
    }
}

/// Client-side 1-tap encrypted bidirectional delta sync with a previously paired peer.
pub async fn sync_with_peer(
    storage: &SqliteStorage,
    peer: &SyncPeer,
) -> Result<SyncSessionReport, String> {
    sync_with_peer_timeout(storage, peer, CONNECT_TIMEOUT, true).await
}

/// Configurable-timeout variant used by silent background auto-sync (short timeout so offline
/// peers fail fast without blocking the UI).
pub async fn sync_with_peer_timeout(
    storage: &SqliteStorage,
    peer: &SyncPeer,
    connect_timeout: Duration,
    allow_mdns: bool,
) -> Result<SyncSessionReport, String> {
    let saved_ep = peer
        .last_endpoint
        .as_deref()
        .filter(|ep| ep.contains(':'))
        .map(str::to_string);

    let shared_key = decode_key_32(&peer.shared_key_hex)?;
    let local_id = storage.device_id()?;

    let mut active_endpoint = if let Some(ep) = saved_ep {
        ep
    } else if allow_mdns {
        let pid = peer.peer_id;
        let mdns_timeout = connect_timeout.min(Duration::from_millis(1800));
        tokio::task::spawn_blocking(move || discover_peer_endpoint_mdns(pid, mdns_timeout))
            .await
            .ok()
            .flatten()
            .ok_or_else(|| {
                format!(
                    "No host address (IP:port) saved for '{}'. Pair or trigger sync from that device.",
                    peer.device_name
                )
            })?
    } else {
        return Err(format!(
            "No host address (IP:port) saved for '{}'.",
            peer.device_name
        ));
    };

    let mut stream =
        match tokio::time::timeout(connect_timeout, TcpStream::connect(&active_endpoint)).await {
            Ok(Ok(s)) => s,
            first_err => {
                let discovered = if allow_mdns {
                    let pid = peer.peer_id;
                    let mdns_timeout = connect_timeout.min(Duration::from_millis(2000));
                    tokio::task::spawn_blocking(move || {
                        discover_peer_endpoint_mdns(pid, mdns_timeout)
                    })
                    .await
                    .ok()
                    .flatten()
                } else {
                    None
                };

                if let Some(fresh_ep) = discovered.filter(|ep| ep != &active_endpoint) {
                    active_endpoint = fresh_ep;
                    tokio::time::timeout(connect_timeout, TcpStream::connect(&active_endpoint))
                        .await
                        .map_err(|_| format!("Connection to {active_endpoint} timed out"))?
                        .map_err(|e| {
                            format!(
                                "Could not reach {} at {active_endpoint}: {e}",
                                peer.device_name
                            )
                        })?
                } else {
                    return match first_err {
                        Err(_) => Err(format!(
                            "Connection to {active_endpoint} timed out (check Wi-Fi and firewall port 48721)"
                        )),
                        Ok(Err(e)) => Err(format!(
                            "Could not reach {} at {active_endpoint}: {e}",
                            peer.device_name
                        )),
                        Ok(Ok(_)) => unreachable!(),
                    };
                }
            }
        };

    let client_nonce: [u8; 12] = random_bytes();
    write_frame(
        &mut stream,
        &WireFrame::SyncHello {
            peer_id: local_id,
            client_nonce_hex: hex::encode(client_nonce),
        },
    )
    .await?;

    let server_challenge = match read_frame(&mut stream).await? {
        WireFrame::SyncChallenge {
            server_id,
            server_challenge_hex,
        } => {
            if server_id != peer.peer_id {
                return Err("Remote peer identity mismatch".to_string());
            }
            hex::decode(&server_challenge_hex)
                .map_err(|_| "Invalid server challenge hex".to_string())?
        }
        WireFrame::Error { message } => return Err(format!("Sync rejected: {message}")),
        _ => return Err("Unexpected handshake frame".to_string()),
    };

    let session_key = derive_session_key(&shared_key, &client_nonce, &server_challenge);
    let since = since_with_skew_margin(peer.last_synced_at);
    let local_records = storage.export_sync_records_since(since)?;

    let push = SyncPushPayload {
        since,
        records: local_records,
    };
    let push_bytes = serde_json::to_vec(&push).map_err(|e| format!("Serialize error: {e}"))?;
    let (p_nonce, p_ct) = aead_encrypt(&session_key, &push_bytes)?;

    write_frame(
        &mut stream,
        &WireFrame::SyncPush {
            nonce_hex: p_nonce,
            ciphertext_hex: p_ct,
        },
    )
    .await?;

    match read_frame(&mut stream).await? {
        WireFrame::SyncReply {
            nonce_hex,
            ciphertext_hex,
        } => {
            let pt = aead_decrypt(&session_key, &nonce_hex, &ciphertext_hex)?;
            let reply: SyncReplyPayload = serde_json::from_slice(&pt)
                .map_err(|e| format!("Malformed sync reply: {e}"))?;

            let local_applied = storage.apply_sync_records_for_peer(
                reply.records,
                &peer.device_name,
                peer.last_synced_at,
            )?;
            let now = Date::now();
            storage.touch_peer_sync(peer.peer_id, now, Some(&active_endpoint))?;

            Ok(SyncSessionReport {
                peer_name: peer.device_name.clone(),
                local_applied,
                remote_applied: reply.applied_on_server,
                synced_at: now,
            })
        }
        WireFrame::Error { message } => Err(format!("Sync failed on remote host: {message}")),
        _ => Err("Unexpected reply frame during sync".to_string()),
    }
}

/// Silently attempts fast delta sync with every reachable paired peer (ignores offline peers).
/// Used for automatic sync on open/save and headless `Journal --sync-now`.
pub async fn sync_all_reachable_peers(
    storage: &SqliteStorage,
    connect_timeout: Duration,
) -> Vec<SyncSessionReport> {
    let Ok(peers) = storage.list_peers() else {
        return Vec::new();
    };
    let mut reports = Vec::new();
    for peer in peers {
        if let Ok(rep) = sync_with_peer_timeout(storage, &peer, connect_timeout, true).await {
            reports.push(rep);
        }
    }
    reports
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::JournalStorage;

    #[test]
    fn test_pairing_uri_roundtrip_and_qr_svg() {
        let info = PairingInfo {
            endpoint: "192.168.1.42:48721".to_string(),
            host_id: Uuid::now_v7(),
            host_name: "Nindor's CachyOS PC".to_string(),
            token_hex: "ab".repeat(32),
        };
        let uri = info.to_uri();
        assert!(uri.starts_with("journal-pair://v1?"));
        let parsed = PairingInfo::from_uri(&uri).unwrap();
        assert_eq!(parsed, info);

        let svg = render_qr_svg(&uri).unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[tokio::test]
    async fn test_full_encrypted_pairing_and_bidirectional_sync_no_zombies() {
        let host_db = SqliteStorage::in_memory().unwrap();
        let phone_db = SqliteStorage::in_memory().unwrap();

        // Both devices start 100% standalone
        assert!(!host_db.has_paired_peers().unwrap());
        assert!(!phone_db.has_paired_peers().unwrap());

        // Host creates an entry before pairing
        let t1 = Date::parse_iso8601("2026-12-05T10:00:00+01:00").unwrap();
        let host_entry = host_db
            .create_entry("Host Note".to_string(), t1, "Written on Linux".to_string())
            .unwrap();

        // Phone creates its own entry before pairing
        let t2 = Date::parse_iso8601("2026-12-05T10:05:00+01:00").unwrap();
        let phone_entry = phone_db
            .create_entry("Phone Note".to_string(), t2, "Written on Android".to_string())
            .unwrap();

        // Start host server on ephemeral port
        let server = SyncServerHandle::start(host_db.clone(), "Desktop PC".to_string(), Some(0))
            .await
            .unwrap();
        let session = server.open_pairing_window(60).unwrap();
        // Replace detected LAN IP with 127.0.0.1 for deterministic local loopback test
        let loopback_uri = PairingInfo {
            endpoint: format!("127.0.0.1:{}", server.bind_addr.port()),
            ..session.info.clone()
        }
        .to_uri();

        // Phone pairs via QR URI
        let paired_host = pair_with_uri(&phone_db, "Pixel 9", &loopback_uri)
            .await
            .unwrap();
        assert_eq!(paired_host.device_name, "Desktop PC");
        assert!(host_db.has_paired_peers().unwrap());
        assert!(phone_db.has_paired_peers().unwrap());

        // Single-use token: second pairing attempt with same QR URI MUST fail!
        let rogue_db = SqliteStorage::in_memory().unwrap();
        let rogue_err = pair_with_uri(&rogue_db, "Attacker", &loopback_uri)
            .await
            .unwrap_err();
        assert!(rogue_err.contains("closed or expired"));

        // Unauthorized peer sync attempt MUST fail!
        let fake_peer = SyncPeer {
            peer_id: paired_host.peer_id,
            device_name: "Desktop PC".to_string(),
            shared_key_hex: "ff".repeat(32),
            last_endpoint: Some(format!("127.0.0.1:{}", server.bind_addr.port())),
            paired_at: Date::now(),
            last_synced_at: None,
        };
        let unauth_err = sync_with_peer(&rogue_db, &fake_peer).await.unwrap_err();
        assert!(unauth_err.contains("Unauthorized"));

        // 1-tap encrypted bidirectional sync!
        let report1 = sync_with_peer(&phone_db, &paired_host).await.unwrap();
        assert_eq!(report1.local_applied.added, 1);
        assert_eq!(report1.remote_applied.added, 1);
        assert_eq!(host_db.load_all().unwrap().len(), 2);
        assert_eq!(phone_db.load_all().unwrap().len(), 2);

        // Delete host_entry on Desktop (creates content-wiped tombstone because paired)
        host_db.delete_entry(host_entry.id).unwrap();
        assert_eq!(host_db.load_all().unwrap().len(), 1);
        assert_eq!(host_db.tombstone_count().unwrap(), 1);

        // Refresh paired_host from DB so last_synced_at is populated, then sync again!
        let paired_host_2 = phone_db.list_peers().unwrap().remove(0);
        let report2 = sync_with_peer(&phone_db, &paired_host_2).await.unwrap();
        assert_eq!(report2.local_applied.deleted, 1);
        assert_eq!(phone_db.load_all().unwrap().len(), 1);
        assert_eq!(phone_db.load_all().unwrap()[0].id, phone_entry.id);
        assert_eq!(host_db.load_all().unwrap().len(), 1);

        // Verify zero zombies on third sync
        let paired_host_3 = phone_db.list_peers().unwrap().remove(0);
        let report3 = sync_with_peer(&phone_db, &paired_host_3).await.unwrap();
        assert_eq!(report3.local_applied.total_changes(), 0);
        assert_eq!(report3.remote_applied.total_changes(), 0);
        assert_eq!(host_db.load_all().unwrap().len(), 1);
        assert_eq!(phone_db.load_all().unwrap().len(), 1);

        // Server emitted events for UI refresh
        let events = server.drain_events();
        assert!(events.len() >= 2);
        server.stop();
    }
}
