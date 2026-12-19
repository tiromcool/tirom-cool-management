fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().build())
        .run(tauri::generate_context!())
        .expect("خطا در اجرای برنامه مدیریت سردخانه تیروم");
}