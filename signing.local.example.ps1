# 签名配置模板
#
# 用法：复制本文件为 signing.local.ps1，填上你自己的密码。
# signing.local.ps1 已被 .gitignore 排除，不会进仓库。
#
# 没有 signing.local.ps1 时，pack.ps1 会报错并提示你创建。

$ksPath   = "$env:USERPROFILE\.reeflog\keystore.jks"
$ksPass   = "在这里填 keystore 密码"
$keyAlias = "yugang"
$keyPass  = "在这里填 key 密码"   # 通常与 keystore 密码相同
