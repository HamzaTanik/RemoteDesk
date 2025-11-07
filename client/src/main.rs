#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use webrtc::api::media_engine::{MediaEngine, MIME_TYPE_VP8};
use webrtc::api::APIBuilder;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;

#[tauri::command]
async fn start_webrtc_session() -> Result<(), String> {
    let mut m = MediaEngine::default();
    m.register_default_codecs().map_err(|e| e.to_string())?;
    let api = APIBuilder::new().with_media_engine(m).build();
    let config = RTCConfiguration {
        ice_servers: vec![
            RTCIceServer {
                urls: vec!["stun:stun.l.google.com:19302".to_owned()],
                ..Default::default()
            },
            RTCIceServer {
                urls: vec!["turn:your_public_ip:3478".to_owned()],
                username: "user".to_owned(),
                credential: "password".to_owned(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let peer_connection = api.new_peer_connection(config).await.map_err(|e| e.to_string())?;
    peer_connection.on_peer_connection_state_change(Box::new(move |s: RTCPeerConnectionState| {
        println!("Peer Connection State has changed: {}", s);
        Box::pin(async {})
    }));
    Ok(())
}

#[derive(serde::Deserialize)]
struct QualitySettings {
    resolution: String,
    fps: u32,
}

#[tauri::command]
fn set_quality_settings(settings: QualitySettings) {
    println!("Setting quality to: {} @ {} FPS", settings.resolution, settings.fps);
}

#[derive(serde::Deserialize)]
struct MouseEvent {
    x: f64,
    y: f64,
    button: Option<u16>,
}

#[derive(serde::Deserialize)]
struct KeyboardEvent {
    key: String,
}

#[tauri::command]
fn send_mouse_event(event: MouseEvent) {
    println!("Mouse event: x={}, y={}, button={:?}", event.x, event.y, event.button);
}

#[tauri::command]
fn send_keyboard_event(event: KeyboardEvent) {
    println!("Keyboard event: key={}", event.key);
}

#[derive(serde::Deserialize)]
struct FileChunk {
    file_id: String,
    chunk_index: u64,
    data: Vec<u8>,
}

#[tauri::command]
fn send_file_chunk(chunk: FileChunk) {
    println!("Received file chunk {} for file {}", chunk.chunk_index, chunk.file_id);
}

#[tauri::command]
fn send_chat_message(message: String) {
    println!("New chat message: {}", message);
}

#[tauri::command]
fn sync_clipboard(content: String) {
    println!("Syncing clipboard content: {}", content);
}


fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            start_webrtc_session,
            set_quality_settings,
            send_mouse_event,
            send_keyboard_event,
            send_file_chunk,
            send_chat_message,
            sync_clipboard
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
