# 鳄龟截图 SnapTurtle

<img src="web/icons/pwa-192.png" width="88" height="88" alt="鳄龟截图" align="right" />

[![许可](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF-MIT-5eead4?style=flat-square)](LICENSE)[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)[![Vue](https://img.shields.io/badge/Vue-3-42b883?style=flat-square&logo=vuedotjs&logoColor=white)](https://vuejs.org)[![Rust](https://img.shields.io/badge/Rust-2024-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)

站点 [snap.guohv.com](https://snap.guohv.com/)，眼下是一页占位，正式官网等桌面端成型再换。

截图、标注、识字、归档，都在一个本地程序里。

按下热键框一块区域，画上去的箭头和方框是对象，不是像素，随时能改；框里的文字就地识别、就地翻译；截下来的东西有地方放，也能被命令行和编辑器调用。全程不联网，除非你自己选择接入模型服务。

## 能做什么

- **抓屏**：整屏、窗口、区域、滚动长图，全局热键与鼠标手势，框选时实时放大镜与像素坐标
- **标注**：矩形、圆形、箭头、直线、序号、高亮、马赛克、文字、步骤标注；每个元素独立可选，改颜色、改线宽、改层级、挪位置、撤销重做，工程文件可保存后再打开
- **识别与翻译**：本地 OCR 走系统能力或自带小模型，截图不出本机；需要更好的译文时，可填自己的模型接口地址与密钥，直连，不经第三方中转；原文与译文并排对照，术语表把固定译法沉淀下来
- **归档**：按项目分组的本地图库，支持标签、检索、批量导出；文件落在自己指定的目录
- **对外接口**：命令行调用、浏览器扩展、插件与 MCP 接口，便于接进脚本与编辑器

## 不做的事

- 不做图像创作：抠图、重绘、扩图、物体擦除都不在范围内
- 不做账号、云同步、团队协作
- 不做静默上传、不做捆绑安装

## 技术栈

桌面外壳 Tauri 2，界面 Vue 3 + TypeScript，系统能力用 Rust：抓屏与覆盖层、全局热键、本地推理、更新验签。

## 目录结构

```
snap-turtle/
├── apps/
│   ├── desktop/          # Tauri 2 桌面端
│   │   ├── src/          # Vue 3 + TypeScript 界面层
│   │   └── src-tauri/    # Rust 能力层
│   ├── web/              # 官网（纯静态）
│   └── extension/        # 浏览器扩展（MV3）
├── packages/
│   ├── ui/               # 共用组件与设计令牌
│   ├── i18n/             # 语言包 zh-CN / en-US
│   └── shared/           # 类型、常量、工具
├── crates/
│   ├── SnapTurtle-capture/  # 抓屏
│   ├── SnapTurtle-overlay/  # 覆盖层与贴图窗口
│   ├── SnapTurtle-hotkey/   # 全局热键与鼠标手势
│   ├── SnapTurtle-ai/       # OCR / 翻译 / 推理
│   └── SnapTurtle-update/   # 更新与验签
├── docs/
└── scripts/
```

## 工程约定

**工具链**

- 包管理：pnpm（workspace），不混用 npm / yarn
- 前端构建：Vite；Rust：Cargo workspace
- 语言：TypeScript `strict`，不裸用 `any`；Rust 过 `clippy -D warnings`
- 格式化：Prettier（前端）、rustfmt（Rust），提交前由 lint-staged 统一执行
- 提交信息：Conventional Commits（`feat` / `fix` / `docs` / `refactor` / `chore` / `perf`）
- 分支：`main` 保护，功能走 `feat/*`，发版打 `v*` 标签
- 版本：语义化，桌面端与官网各自独立计数，0.x 阶段不承诺兼容

**路径**

- 构建产物统一输出到各包 `dist/`
- 用户配置：`%APPDATA%\SnapTurtle\config.json`（macOS 对应 `~/Library/Application Support/SnapTurtle`）
- 模型文件：`%LOCALAPPDATA%\SnapTurtle\models`，与主程序分离，便携版指向 U 盘
- 截图库：`%USERPROFILE%\Pictures\SnapTurtle`，可在设置中改
- 前端别名：`@/` 指向当前包 `src`，`@ui/` 指向 `packages/ui`

**端口**

- 桌面端开发：5173
- 官网开发：5174

**文案**

- 界面、官网、错误提示的所有可见文字一律走 i18n key，不在组件里硬编码中英文
- 新增 key 同时补 `zh-CN` 与 `en-US`，缺一由 `scripts/i18n-check.mjs` 在 CI 拦下

**性能预算**（CI 校验，超限即失败）

- 安装包 ≤ 20 MB（不含按需下载的模型）
- 冷启动到可截图 ≤ 500 ms
- 常驻内存 ≤ 80 MB
- 首次截图到遮罩出现 ≤ 120 ms

## 站点占位

`web/index.html` 是单独一页，跟桌面端不共用代码，交给 Cloudflare Worker 的 assets 直接对外，绑 `snap.guohv.com`。

```powershell
npm install
npm run dev      # 本地起在 8787
npm run deploy   # 发布
```

配置全在根目录 `wrangler.jsonc`：Worker 名 `snap-turtle`，资源目录 `./web`，`routes` 里写着 `snap.guohv.com` 并开了 `custom_domain`。换域名只改这一处，改完重新发布，解析记录由 Worker 自己建；域名不在同一个 Cloudflare 账号下会失败。

## 发布上线

推 `main` 就是上线，`.github/workflows/deploy.yml` 里只有一步 `npx --yes wrangler@4 deploy`，没有构建（官网这页是手写的静态文件，等换成构建产物再补这一步）。手动发一次时用 `npm run deploy`，控制台的 Workers & Pages 里能看到版本列表与回滚入口。

**Cloudflare 侧**

令牌在控制台右上角头像 → API 凭据 → API 令牌 → 创建自定义令牌，权限三组：

| 权限 | 范围 | 少了会怎样 |
| --- | --- | --- |
| Workers Scripts → 编辑 | 账户 | 传不上去，第一步就 403 |
| Workers Routes → 编辑 | 区域 `guohv.com` | 绑不上 `snap.guohv.com` |
| Account Settings → 读取 | 账户 | 不带账号 ID 跑时会卡住 |

建完那串值只显示一次，先复制走。

**GitHub 侧**

仓库 → Settings → Secrets and variables → Actions → New repository secret，两条：

- `CLOUDFLARE_API_TOKEN`：上一步的令牌值
- `CLOUDFLARE_ACCOUNT_ID`：账号 ID，控制台首页右栏或 `npx wrangler whoami` 都能看到

密钥按仓库各存一份，不跨仓库共享。桌面端的安装包将来走 Releases，仓库里有 `v*` 标签的约定，发布前先把标签打上，安装包与 `latest.json` 一起传。

**协议**

- 代码 MIT，模型与字体各自遵循上游许可
