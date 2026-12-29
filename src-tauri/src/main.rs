// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{LogicalPosition, Manager};

/// 浮窗显示:主窗口缩到任务栏,浮窗置顶出现在屏幕右下角
#[tauri::command]
fn show_float(app: tauri::AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.minimize();
    }
    if let Some(float) = app.get_webview_window("float") {
        position_float(&float);
        let _ = float.show();
    }
}

/// 恢复主窗口:隐藏浮窗,主窗口从任务栏还原并获得焦点
#[tauri::command]
fn restore_main(app: tauri::AppHandle) {
    if let Some(float) = app.get_webview_window("float") {
        let _ = float.hide();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // 预定位浮窗到屏幕右下角
            if let Some(float) = app.get_webview_window("float") {
                position_float(&float);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![show_float, restore_main])
        .on_window_event(|window, event| {
            // 主窗口获得焦点时(如点击任务栏图标),自动收起浮窗
            if window.label() == "main" {
                if let tauri::WindowEvent::Focused(true) = event {
                    let app = window.app_handle();
                    if let Some(float) = app.get_webview_window("float") {
                        let _ = float.hide();
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run clock");
}

/// 将浮窗贴主屏右下角(略微抬高,避开任务栏)
fn position_float(float: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = float.primary_monitor() {
        let size = monitor.size();
        let scale = monitor.scale_factor().max(1.0);
        let w = 250.0_f64;
        let h = 92.0_f64;
        let x = ((size.width as f64) / scale) - w - 24.0;
        let y = ((size.height as f64) / scale) - h - 96.0;
        let _ = float.set_position(LogicalPosition::new(x.max(0.0), y.max(0.0)));
    }
}
