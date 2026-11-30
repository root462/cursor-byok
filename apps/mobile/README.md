# Cursor BYOK 手机端

在桌面端打开 **设置 → 功能与计费 → 手机遥控**，开启遥控并点击 **配对手机**，再用手机应用扫描应用配对二维码。要操作 Cursor 会话，请先启用桌面端的 Cursor 接管，并打开 Cursor 的 Agents Window。

手机应用通过加密连接直连电脑或使用配置的 iroh 中继，不需要 `cloudflared`。浏览器入口需要电脑安装 `cloudflared`，且其临时隧道处于连接状态。两种入口使用同一个一次性配对码，任一入口成功后该码就会失效。关闭遥控会断开当前连接；若不再信任某台设备，请在桌面端移除它。

## 构建 Android APK

安装 JDK 17、Android SDK/NDK 和 Rust Android 目标 `aarch64-linux-android`，然后在 `apps/mobile` 下运行：

```sh
npm ci
npm run android:build
```

该命令生成 Android 工程、加入扫码应用所需的通知与前台服务配置，并构建 arm64 APK。发布给其他用户前需要自行签名。手机界面使用 `server/src/remote/client/`，无需单独构建前端。
