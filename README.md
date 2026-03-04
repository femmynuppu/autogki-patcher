<br>
<p align="center">
  <h1 align="center">AutoGKI Patcher 🚀</h1>
  <p align="center">
    A professional, automated GUI toolkit for Android device patching, featuring Auto-Patching (Kernel/Boot), ADB/Fastboot utilities, and an APK installer. Built with Tauri v2 (Rust + Vue 3).
  </p>
</p>

## ✨ Features

- **Auto Patcher:** Drag-and-drop a `boot.img` or `init_boot.img`, selectively patch it using AnyKernel3, and optionally auto-flash it directly to the device.
- **Fastboot Utilities:** One-click operations to Reboot to System, Recovery, Bootloader, FastbootD, and Erase FRP/Mac partitions.
- **ADB Tools:** Rapidly reboot connected authorized devices into various operational modes directly from the GUI.
- **Advanced APK Installer:** Drag-and-drop support for installing standard `APK`, split `APKS`, and `XAPK` files via integrated Bundletool support.
- **Live Terminal Drawer:** Real-time output streaming from all ADB and Fastboot backend processes directly into the frontend UI.
- **Multi-Language (i18n):** Full localization support for English, Indonesian (ID), Spanish (ES), and Traditional/Simplified Chinese (ZH).
- **Premium UI:** Hardware-accelerated glassmorphism design supporting both Dark and Light themes.

## 🛠️ Requirements

To compile and execute the project from source, ensure the following dependencies are installed on your host machine:

- [Node.js](https://nodejs.org/) (v18 or higher)
- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Visual Studio 2022 Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (Ensure **"Desktop development with C++"** is checked)
- *(Optional)* For cross-compiling to Qualcomm ARM64: Include **"MSVC v143 - VS 2022 C++ ARM64 build tools"** in the VS Installer.

## 💻 Development Setup

```bash
# Clone the repository
git clone https://github.com/femmynuppu/autogki-patcher.git
cd autogki-patcher

# Install frontend dependencies
npm install

# Run the Tauri development server (Live Reload)
npm run tauri dev
```

## 📦 Building for Production

To package the application into a distributable, standalone Windows NSIS Installer (`.exe`):

```bash
# Compile for standard Windows Intel/AMD (x86_64)
npm run tauri build -- --target x86_64-pc-windows-msvc

# Compile for Windows ARM64 (Qualcomm Snapdragon)
npm run tauri build -- --target aarch64-pc-windows-msvc
```

The compiled installer will be located in the corresponding target directory:
`src-tauri/target/<target-triple>/release/bundle/nsis/`

## 👨‍💻 Author
Created by [@femmynuppu](https://github.com/femmynuppu).

## 📄 License
MIT License
