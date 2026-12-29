# 时钟 (Clock)

服务器对时的全屏时钟 —— Tauri 桌面应用,支持全屏显示与桌面浮窗。

![主窗口](docs/screenshots/main.png)
![Tauri 原生运行](docs/screenshots/native.png)
![浮窗模式](docs/screenshots/float.png)

## 功能

- **服务器对时**:启动与每 60 秒自动通过 HTTP `Date` 响应头同步服务器时间(按 NTP 思路以往返延迟一半补偿单程网络耗时,3 次探测取延迟最小的一次);失败时回退公网毫秒级时间源,再失败则沿用本地时钟。对时结果以顶部通知条提示:首次报告结果后自动消失,之后仅状态变化(失败/恢复)才提醒。
- **全屏显示**:右下角按钮一键进入/退出全屏(桌面端调用原生窗口全屏,浏览器端使用 Fullscreen API)。
- **桌面浮窗**(Tauri 应用):右下角「浮窗」按钮 → 主窗口缩到任务栏,一枚置顶小钟出现在屏幕右下角;小窗可任意拖动,点击恢复按钮(或任务栏图标)还原主窗口。
- 极简界面:纯黑背景、等宽数字、冒号随秒呼吸、鼠标静止自动隐藏光标。

## 目录结构

```
clock-tauri/
├── ui/index.html          # 单文件前端(浏览器直接打开也可用,浮窗按钮仅 Tauri 内显示)
├── src-tauri/
│   ├── src/main.rs        # 浮窗显示/恢复主窗口命令
│   ├── tauri.conf.json    # 双窗口配置:main(主窗) + float(置顶无边框浮窗)
│   ├── capabilities/      # Tauri v2 权限
│   └── icons/             # 应用图标(png/ico)
└── release/               # 直接启动的可执行文件(免安装)
```

## 构建与直接启动

### Windows(产出直启 exe)

1. 安装 [Rust](https://rustup.rs) 与 Visual Studio C++ Build Tools
2. 在 `src-tauri` 目录执行:

```powershell
cargo build --release
```

3. 产物 `src-tauri\target\release\clock.exe` 复制到 `release\` 文件夹,双击即用(免安装;系统需自带 WebView2,Win10/11 默认已装)。

> 打安装包(NSIS/MSI)可另装 Tauri CLI:`cargo install tauri-cli` 后执行 `cargo tauri build`。

### Linux(Debian/Ubuntu)

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential pkg-config librsvg2-dev
cargo build --release        # 产物 src-tauri/target/release/clock
```

### macOS

需先生成 icns:`npx @tauri-apps/cli icon src-tauri/icons/icon.png`,再 `cargo build --release`。

## 浏览器直接使用

`ui/index.html` 为单文件应用,任何静态服务器托管即可使用全屏与服务器对时功能(浮窗按钮仅在 Tauri 应用内显示)。

## 开源许可

[MIT](LICENSE)
