# 上传到 GitHub：一步一步照着做

> 全程只用浏览器，不用命令行。

---

## 第一步：确认要传哪些（这一步错了后面全白搭）

打开 `F:\NOT GAME\programming\project\VS Code\Rust\yugang_app`，**只选下面这些**：

### ✅ 要传的

| 名称 | 类型 | 说明 |
|---|---|---|
| `src` | 文件夹 | 全部 Rust 源码 |
| `android` | 文件夹 | manifest + Java 返回桥 + 图标资源 |
| `assets` | 文件夹 | 图标 + 三个 OFL 字体 + FONTS.md |
| `docs` | 文件夹 | 截图 + 本文件 |
| `.cargo` | 文件夹 | 编译目标配置（可能是隐藏文件夹，需要开启"显示隐藏项目"） |
| `Cargo.toml` | 文件 | |
| `Cargo.lock` | 文件 | |
| `README.md` | 文件 | 仓库首页显示的内容 |
| `LICENSE` | 文件 | MIT 协议 |
| `.gitignore` | 文件 | |
| `pack.ps1` | 文件 | 打包脚本 |
| `build.bat` | 文件 | 一键打包 |
| `signing.local.example.ps1` | 文件 | 签名配置模板 |
| `TODO.md` | 文件 | 待办 |

**约 40 个文件，合计 16 MB 左右。**

### ❌ 绝对不要传的

| 名称 | 原因 |
|---|---|
| `target` | 4.4 GB、上万个文件，网页上传会直接卡死。这只是编译缓存 |
| `ReefLog-v0.10.1-arm64.apk` | 安装包不进代码仓库，走 Release 附件（第四步） |
| `signing.local.ps1` | **已经不在这个文件夹里了**，它在 `C:\Users\你的用户名\.reeflog\` |
| `keystore.jks` | 同上，签名私钥，泄露=别人能冒充你发更新 |

> 网页上传**不读 `.gitignore`**，你拖什么就传什么。所以只能靠手动筛。

---

## 第二步：建仓库

1. 打开 <https://github.com>，登录
2. 右上角 **+** → **New repository**
3. 填写：
   - **Repository name**：`reef-log`
   - **Description**：`礁石日志 · ReefLog — A reef aquarium logbook for Android: water parameters, cycling plans, livestock & diseases. Rust + egui.`
   - 选 **Public**
   - 下面三个勾选框（Add a README / .gitignore / license）**全部不勾**
4. **Create repository**

---

## 第三步：上传文件

创建完会出现一个空仓库页面，中间有一行：

> **…or upload an existing file**

点这个链接（或者直接访问 `https://github.com/你的用户名/reef-log/upload/main`）。

然后：

1. 打开本地文件夹，**框选上面「要传的」那批**（按住 Ctrl 点选）
2. 拖进浏览器里那个虚线框
3. 等进度条走完（约 16 MB，视网速 10 秒到 1 分钟）
4. 页面下方 **Commit changes** 输入框填：`init: ReefLog v0.10.1`
5. 点绿色按钮 **Commit changes**

刷新页面，你应该能看到 README 渲染出来的介绍和截图。

> 拖文件夹时浏览器会保留目录结构，`src/` 里的文件会正确地进到 `src/` 下，不会摊平。

---

## 第四步：把 APK 挂到 Release（别人才能下载安装）

仓库首页**右侧栏** → 找到 **Releases** → 点 **Create a new release**。

1. **Choose a tag** → 输入 `v0.10.1` → 点出现的 **Create new tag: v0.10.1 on publish**
2. **Release title**：`v0.10.1 — 首个公开版本`
3. **Describe this release** 粘贴：

```markdown
首个公开版本。

## 功能
- 五种鱼缸系统：JB 厚沙 / 纯厚沙 / 柏林 / 隔离缸 / 断枝缸，各自独立开缸计划
- 19 项水质参数，区间条 + 偏高怎么降 / 偏低怎么补
- 日历回看 + 日记对比（vs 前一天 / 一周前）
- 48 种生物图鉴、16 种疾病处理
- 设备自定义、7 个计算器、5 套配色（天亮/天黑自动切换）

## 安装
下载 `ReefLog-v0.10.1-arm64.apk`，允许「未知来源」安装。
**仅支持 arm64 安卓 8.0+**（绝大多数 2019 年后的手机）。

## 已知限制
- 底栏没有真实背景模糊
- 编辑页输入框会抢占拖动
```

4. **Attach binaries** → 把 `ReefLog-v0.10.1-arm64.apk` 拖进去（15.3 MB，没超 2 GB 限制）
5. 点 **Publish release**

---

## 第五步：装修仓库信息（很多人漏掉这步）

仓库首页右上角，About 那一栏有个 **⚙️ 齿轮图标**，点开：

| 字段 | 填什么 |
|---|---|
| **Description** | `礁石日志 · ReefLog — A reef aquarium logbook for Android: water parameters, cycling plans, livestock & diseases. Rust + egui.` |
| **Website** | 留空 |
| **Topics** | 一个一个加：`rust` `egui` `android` `reef-tank` `saltwater-aquarium` `reef` `apk` |

**Topics 很重要**——别人搜 `rust android app` 或 `reef tank app` 时能不能找到你，全靠它。

---

## 常见问题

**Q：上传时报 `Yowza, that's a big file!`**
拖进了 `target/`。刷新页面重来，按第一张表只选源码。

**Q：想改代码**
点进文件 → 右上角**铅笔图标**直接编辑 → 页面底部 Commit。改完记得同步更新 README 里的版本号。

**Q：以后出新版本**
网页上改完代码 → Releases → 新建 tag（比如 v0.10.2）→ 传新 APK。

**Q：别人能直接编译吗**
可以，但要注意签名：仓库里只有模板 `signing.local.example.ps1`，别人得自己生成 keystore 才能打出可安装的包。
