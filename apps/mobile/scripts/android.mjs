import { cpSync, readFileSync, writeFileSync } from 'node:fs';

const source = new URL('../src-tauri/android/', import.meta.url);
const main = new URL('../src-tauri/gen/android/app/src/main/', import.meta.url);
for (const file of ['MainActivity.kt', 'Work.kt']) {
  cpSync(new URL(file, source), new URL(`java/dev/cursorbyok/mobile/${file}`, main));
}
cpSync(new URL('res/', source), new URL('res/', main), { recursive: true });

const manifest = new URL('AndroidManifest.xml', main);
let xml = readFileSync(manifest, 'utf8');
for (const permission of [
  'VIBRATE', 'POST_NOTIFICATIONS', 'FOREGROUND_SERVICE', 'FOREGROUND_SERVICE_REMOTE_MESSAGING',
]) {
  const name = `android.permission.${permission}`;
  if (!xml.includes(`android:name="${name}"`)) {
    xml = xml.replace(/<application\b/, `<uses-permission android:name="${name}" />\n    <application`);
  }
}
if (!xml.includes('android:name=".Work"')) {
  xml = xml.replace('</application>', '    <service android:name=".Work" android:exported="false" android:foregroundServiceType="remoteMessaging" />\n    </application>');
}
writeFileSync(manifest, xml);
