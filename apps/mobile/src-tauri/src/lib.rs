//! Runs the phone app and gives its page the connection to the computer.
#[cfg(target_os = "android")]
mod android;
mod connection;
mod update;

use tauri::{ipc::Channel, AppHandle, State};

#[tauri::command]
fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

use connection::{Connection, Heard};

#[tauri::command]
async fn dial(
    connection: State<'_, Connection>,
    ticket: String,
    events: Channel<Heard>,
) -> Result<u32, String> {
    connection
        .dial(&ticket, move |heard| events.send(heard).is_ok())
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn say(connection: State<'_, Connection>, id: u32, text: String) {
    connection.say(id, text);
}

#[tauri::command]
fn direct(connection: State<'_, Connection>) -> Option<bool> {
    connection.direct()
}

#[tauri::command]
fn hang_up(connection: State<'_, Connection>, id: u32) {
    connection.hang_up(id);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());
    builder
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .manage(Connection::default())
        .invoke_handler(tauri::generate_handler![
            app_version,
            update::check_update,
            update::open_update,
            dial,
            say,
            direct,
            hang_up
        ])
        .run(tauri::generate_context!())
        .expect("the app did not start");
}
