$ErrorActionPreference = "Stop"
$dir = "F:\NOT GAME\programming\project\VS Code\Rust\yugang_app"
$sdk = "F:\NOT GAME\programming\Android\sdk"
$bt  = "$sdk\build-tools\34.0.0"
$jar = "$sdk\platforms\android-34\android.jar"
$env:JAVA_HOME = "F:\NOT GAME\programming\Android\jdk17"
$py = "C:\Users\furry_caobing\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\python\python.exe"

# 签名配置：优先读 signing.local.ps1（已被 .gitignore 排除）
$ksPath = ""
$ksPass = ""
$keyAlias = "yugang"
$keyPass = ""
. "$env:USERPROFILE\.reeflog\signing.local.ps1"

$abi  = if ($env:REEF_ABI)    { $env:REEF_ABI }    else { "arm64-v8a" }
$tgt  = if ($env:REEF_TARGET) { $env:REEF_TARGET } else { "aarch64-linux-android" }
$name = if ($env:REEF_OUT)    { $env:REEF_OUT }    else { "ReefLog-arm64.apk" }
$out = "$dir\dist"
New-Item -ItemType Directory -Force -Path $out | Out-Null

# 清掉一切旧产物（根目录 + dist），避免旧包混进来
Get-ChildItem $dir -Filter $name -File -ErrorAction SilentlyContinue | Remove-Item -Force
Get-ChildItem $dir -Filter *.idsig -File -ErrorAction SilentlyContinue | Remove-Item -Force
Get-ChildItem $out -Filter *.apk -File -ErrorAction SilentlyContinue | Remove-Item -Force
Get-ChildItem $out -Filter *.idsig -File -ErrorAction SilentlyContinue | Remove-Item -Force

# 1) 图标
& $py -c @"
from PIL import Image
import os
src = Image.open(r'$dir\assets\icon.png')
for name, size in [('mdpi',48),('hdpi',72),('xhdpi',96),('xxhdpi',144),('xxxhdpi',192)]:
    d = r'$dir\android\res\mipmap-' + name
    os.makedirs(d, exist_ok=True)
    src.resize((size,size), Image.LANCZOS).save(os.path.join(d,'ic_launcher.png'))
print('icons ok')
"@

# 2) 资源 + manifest
& "$bt\aapt2.exe" compile --dir "$dir\android\res" -o "$out\compiled.zip"
& "$bt\aapt2.exe" link -o "$out\base.apk" -I $jar --manifest "$dir\android\AndroidManifest.xml" "$out\compiled.zip"

# 3) 塞入 .so
& $py -c @"
import zipfile, shutil
base = r'$out\base.apk'
so = r'$dir\target\$tgt\release\libyugang_app.so'
tmp = r'$out\withlib.apk'
shutil.copyfile(base, tmp)
dex = r'F:\NOT GAME\programming\project\VS Code\Rust\yugang_app\android\classes.dex'
import os as _os
with zipfile.ZipFile(tmp, 'a', zipfile.ZIP_DEFLATED) as z:
    if _os.path.exists(dex):
        z.write(dex, 'classes.dex')
    z.write(so, 'lib/' + '$abi' + '/libyugang_app.so')
print('so added')
"@

# 4) 签名
$sa = @(
    "sign",
    "--ks", "$env:USERPROFILE\.reeflog\keystore.jks",
    "--ks-pass", "pass:$ksPass",
    "--key-pass", "pass:$keyPass",
    "--ks-key-alias", "$keyAlias",
    "--out", "$dir\$name",
    "$out\withlib.apk"
)
& "$bt\apksigner.bat" $sa
Get-Item "$dir\$name" | Select-Object Name, Length | Format-List
Get-ChildItem $dir -Filter *.idsig -File -ErrorAction SilentlyContinue | Remove-Item -Force
Remove-Item "$out\base.apk","$out\withlib.apk","$out\aligned.apk","$out\compiled.zip" -Force -ErrorAction SilentlyContinue
