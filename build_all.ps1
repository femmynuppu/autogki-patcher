Write-Host "Building AutoGKI Patcher..." -ForegroundColor Cyan

# 1. Build Frontend
npm run build

# 2. Build Intel/AMD (x64)
Write-Host "Targeting x64 (Intel/AMD)..." -ForegroundColor Yellow
npx tauri build --target x86_64-pc-windows-msvc

# 3. Build Qualcomm/ARM64
Write-Host "Targeting ARM64 (Qualcomm)..." -ForegroundColor Yellow
npx tauri build --target aarch64-pc-windows-msvc

Write-Host "Done! Check src-tauri/target/release/bundle/nsis/" -ForegroundColor Green
