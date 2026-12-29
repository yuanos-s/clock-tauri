本文件夹用于存放【免安装直接启动】的可执行文件:

- Windows: 在 src-tauri 目录执行 cargo build --release,
  然后把 src-tauri\target\release\clock.exe 复制到本文件夹,双击即用
  (系统需自带 WebView2,Win10/11 默认已装)
- Linux: 产物为 src-tauri/target/release/clock
- macOS: 产物为 src-tauri/target/release/clock

本项目仓库的 release 文件夹自带 Linux x64 版本(如已上传),
其余平台请按 README 自行构建。
