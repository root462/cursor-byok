# Cursor BYOK 手机端

在桌面端打开 **设置 → 手机遥控**，开启遥控并点击 **配对手机**，再用手机应用扫描应用配对二维码。要操作 Cursor 会话，请先启用桌面端的 Cursor 接管，并打开 Cursor 的 Agents Window。

手机应用通过加密连接直连电脑或使用配置的 iroh 中继，不需要 `cloudflared`。浏览器入口需要电脑安装 `cloudflared`，且其临时隧道处于连接状态。两种入口使用同一个一次性配对码，任一入口成功后该码就会失效。关闭遥控会断开当前连接；若不再信任某台设备，请在桌面端移除它。

## 构建 Android APK

安装 JDK 17、Android SDK/NDK 和 Rust Android 目标 `aarch64-linux-android`，然后在 `apps/mobile` 下运行：

```sh
npm ci
npm run android:build
```

该命令生成 Android 工程、加入扫码应用所需的通知与前台服务配置，并构建 arm64 APK。发布给其他用户前需要自行签名。手机界面使用 `server/src/remote/client/`，无需单独构建前端。

## Cnod 更新

桌面端 **设置 → 手机遥控 → 下载 APK** 会直接打开当前已发布的 Android 安装包。Cnod 在 **设置 → 关于** 从同一份 [`updates.json`](updates.json) 手动检查更新，不依赖已配对的电脑。发现新版后由用户下载并确认安装。

### 在 GitHub 发布 Android 版

1. 维护者在 GitHub Actions 配置 `CNOD_ANDROID_KEYSTORE_BASE64`、`CNOD_ANDROID_KEY_ALIAS`、`CNOD_ANDROID_STORE_PASSWORD`、`CNOD_ANDROID_KEY_PASSWORD`。更新要沿用之前的 Android 签名密钥。
2. 将 `src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 和仓库根目录 `Cargo.lock` 中的 Cnod 版本统一为 `MAJOR.MINOR.PATCH`，合入 `master`，再推送 `cnod-v<版本>` 标签。如果默认生成的 Android `versionCode` 不递增，在 Tauri 配置的 `bundle.android.versionCode` 显式设置更高的值。
3. [GitHub Actions](../../.github/workflows/release-cnod-android.yml) 会构建并签名 arm64 APK，检查签名和升级兼容性，发布 `Cnod-android-aarch64.apk`。确认公开下载可用后，工作流才更新 `master` 上的 `android-aarch64` 条目。仓库的 Latest 仍留给桌面版。如果分支保护拒绝工作流写入 `master`，按仓库流程通过 PR 更新该条目。

Cnod 的 macOS 安装包仍单独发布：在对应的 `cnod-v<版本>` Release 上传 `Cnod-darwin-aarch64.dmg` 或 `Cnod-darwin-x86_64.dmg`，验证公开下载后再更新对应的清单条目。
