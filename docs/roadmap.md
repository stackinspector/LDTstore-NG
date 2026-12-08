# Roadmap

按"先能验证、再换实现"的顺序推进。每一项都写清**验收标准**，避免"感觉做完了"。

## 已完成

- [x] **M0 黄金快照**：旧站生产产物冻结在 `../ldtstore-homepage/snapshot/`
      （历史记录；新仓库不再做逐项基线校验）。
- [x] **前端骨架**：Deno + Preact 11，无 `node_modules`，`deno.lock` 锁定依赖。
- [x] **plain 页还原**：预渲染、86 KiB 单文件、0 字节脚本、纯 CSS 三开关、打印样式。
      验收：与旧版对照 `links=310 / headings=185` 全等，正文文本仅多出"简洁版"三字。
- [x] **图形页骨架（瓦片 + 所有应用）**：Fluent 风格磁贴主屏、Windows「所有程序」式分类页、
      右侧抽屉（工具详情 / 分组列表 / 分类列表）、搜索过滤、明暗与移动端适配。
      13 个磁贴 / 8 个分类 chip / 153 个工具；island 19 KiB；无 hydration 警告。

## 进行中

- [ ] **图形页面设计敲定**：当前是 v0 骨架（Fluent + 磁贴 + 所有应用），待评审后再细化视觉。

## 待办（按依赖顺序）

- [ ] **已知小问题**：flex 布局让部分行内元素之间缺少空格（如磁贴标签与图标），暂不修；
      plain 页在无 CSS 时目录退化为嵌套列表，可接受。

- [ ] **R1 富文本链接语法** ⚠️ **必须在 data-processor 定稿 IR 之前完成**
      内容里现在直接写 `<b>`/`<br>`/`<a target="_blank">`，这带来三个问题：
      排版信息泄漏进数据、构建期字符串 hack（旧的 `<a n`）、无法校验。
      待定：段落/换行的映射、粗体、链接语法与转义、渲染出来的 a11y 属性。
      落点：替换 `frontend/src/components/RichText.tsx`，并把 `data/` 里手写 HTML 清掉。
      （**这是之前约好的提醒项。**）

- [x] **R2 handlist 依赖锁定**：按 commit 锁死（`git = ..., rev = ...`）。
      需要确认：构建机/CI 能否直接访问该 remote（旧仓库曾有 GitHub → Forgejo 的
      `insteadOf` rewrite，新仓库要避开这类环境依赖）。

- [x] **R3 data-processor**：Rust，handlist → 校验 → 归一化 IR（含 `ts-rs` 导出 TS 类型）。
      验收：把一个类型写错/引用不存在的名字，能拿到带行列与"你是不是想写 X"的诊断；
      IR 与生成类型（`build/types.ts`）的差异由编译器而非人眼发现。

- [ ] **R4 图形页前端**：首页 / LDTools 主屏 / 分类 / 搜索，岛屿化水合。
      验收：禁用 JS 仍能看到全部内容；首屏 HTML 不再内联 153 张卡片（改为按需）。

- [x] **R5 builder**：`builder/` 以库形式调用 processor，lightningcss 压缩 CSS，
      `deno bundle` + `frontend/render.tsx`（renderToString）生成页面与 JS，全部在内存，
      最后写出确定性 tar（排序 + mode/uid 固定；mtime 用 HEAD 提交时间，工作区不干净时用当前时间）。
      验收：干净工作区连续两次构建哈希相同。
      `serve` binary：轮询源文件，子进程重建，从内存 tar 提供 HTTP。

- [ ] **R6 部署与 CI**：`deploy` 子命令 + 发布后自检（HTTP 200 / 内容摘要 / robots）；
      taroot 用 manifest 决定 `Cache-Control`（HTML `no-cache`，assets `immutable`）。
      验收：一条命令上线，失败自动回滚。

- [ ] **R7 把校验接入 CI**：`deno check`、`deno lint`、`cargo test`、tar 幂等检查、
      `redirect-check --dry-run`（重定向表与 handlist 引用一致）。

## 已定的决策

| 决策 | 结论 |
|---|---|
| 前端框架 | Preact 11（JSX + 函数组件，4KB 级运行时；plain 页不水合） |
| 前端工具链 | Deno，`npm:` 说明符 + `deno.lock`，**不引入打包器**（必要时 `deno bundle`） |
| plain 页 | 0 字节脚本，三个开关用 CSS `:has()` |
| 数据格式 | handlist（YAML 严格子集），不使用 JSON/YAML 直接写内容 |
| JSLDR | 重构中忽略；`page-boot` 属于旧实验支线 |
| 资产命名 | 内容哈希（不再用 commit） |
| IR | 归一化、无 untagged 联合、无 flatten、顺序即数组顺序 |
| 旧界面 | 图形页 UI 视为负资产，整体重做；只保留内容呈现逻辑（plain 页是其最完整形态） |
| 跨类别项目 | **重复是预期语义**：同一工具在 primary 分组出现一次，再以 `[cross]` / `[cross-top]` 出现在其他分组；IR 用 memberships 表达，渲染必须全部保留 |
| 磁贴动作 | `tool` → 打开**分组**列表；`category` → 打开**分类**列表；工具本身是叶子（详情） |
| 视觉基调 | **深色单主题**：壁纸是深色照片，浅色模式不成立；壁纸按周几选取（`{image_root}bg/{0-6}.webp`），用两行内联脚本注入，不依赖岛 |
| 磁贴 | 半透明、**无圆角**、按名称 hash 取色（黄金角散布）；图标放在**方形实心衬底**上，glyph 反白 |
| 布局 | **按设计稿（演示文稿1.pptx）量出来的规格**：两列 × 4 单位宽，每列最多 4 行，分组在列内堆叠且不跨列；磁贴尺寸 `small`(1x1) / `wide`(2x1) / `large`(2x2)；`src/lib/board.ts` 纯函数，预渲染与水合结果一致 |
| 磁贴内容 | 白色线稿图标**居中**（不加衬底），文字在磁贴**右下角** |
| 工具图标 | 每个工具用 `{image_root}icon-tool/{id}.webp`（彩色 128²），加**方形衬底**；只出现在工具列表里 |
| 工具详情 | 在列表**当前层级就地展开**（旧版行为），不再新开一层 |
| `no_icon` | 遵循 handlist 的 `no_icon`：无图标的工具行不渲染 `<img>`（避免破图） |
| `websites_tile` | 工具详情里渲染 3 列磁贴矩阵：灰底、彩色图标、名字右下角；与等价文本链接去重 |
| 搜索 | 顶栏只留搜索图标；输入与结果都在侧栏（同旧版）。索引键是「标题 + keywords」，命中后列工具行并就地展开 |
| 数据形状 v1 | 共享 `content.json`（lists/group_order/tools/search/sides）+ 每页 `page.*.json`；list 键带 `group:`/`category:` 前缀；`hidden` 是数据；富文本改 Markdown（`*_md`）；全 snake_case。详见 `processor/src/ir.rs` |
| 富文本 | Markdown 子集；复制按钮写成 `[📋](copy:…)`，渲染成 `<button data-copy>`，无 JS 时降级为文本 |
| classic 类型 | 沿用 `ldtstore/build/build.ts` 的 button/text/list；`text.footer` 改为可选，`list.content` 限定 `(button\|text)[]`（禁止嵌套列表，生成器强制）；两种变更记录在 handlist 注释与 `processor/README.md` 里 |
| classic 页 | 纯 HTML（0 脚本）：button / text / list 三种节点，list 用原生 `<details>` 展开（旧版是 `onclick="detail()"`）；样式沿用旧版蓝色按钮；两版 HTML，有备案版用 `ldtstore.com.cn` 的 `鲁ICP备2021014114号` |
| 多页面共用一套 JS | 同一份 app.js（由 `build.handlist` 的 `code` 条目放到资产域名）服务 LDTools 与 LDTstore 首页，只有各域名下的 `data/{tool,home}.json` 不同；`content.kind` 决定外壳（顶栏/分类/搜索只在 tool 出现） |
| LDTstore 首页 | 与 LDTools 完全同一套布局规则：**一个分组「首页」**、11 块磁贴（large 4 / wide 5 / small 2）、4 格宽一列（横屏两列，竖屏顺次）；页头只有图标 + `LaodiTeachTips`，没有分类/搜索 |
| 磁贴板对齐 | 严格向上对齐（设计稿如此），不做竖直居中；跨列分组的后续段不带标题，与上一列标题齐平 |
| 分组跨列 | 组从新行开始；一列装不下时折到下一列，标题只跟随第一段（首页只有一个分组，因此标题只出现一次） |
| 侧栏磁贴 | 灰色 3 格宽矩阵，磁贴保留 `small/wide` 尺寸并按首次适配堆叠（与旧版侧栏一致） |
| 首页数据 | `data/home/major.handlist` 改为"每项一列、`tile` 即尺寸"的新格式；`sides.handlist` 的尺寸同步为 small/wide |
| data-processor | 完成：`processor/` 读 `data/*.handlist`，以库形式被 builder 调用；CLI 仍可写 `build/ir/*.json` 供检查 |
| 移除 `columns` | 旧字段用于把长链接列表排成两列；显示内部名称后无法这样排版，已从 handlist 与 `model::Tool` 移除 |
| 类型单一来源 | handlist 输入模型在 `processor/src/model.rs`（serde + schemars，校验时内存生成 schema），IR 在 `processor/src/ir.rs`（serde + ts-rs → `build/types.ts`）；TypeScript 类型与 JSON Schema 均不再手写，也不入库 |
| IR 来源 | 唯一来源是 processor：builder 以库形式调用它，IR 只在内存；`build/ir/` 仅是 CLI 的调试输出 |
| handlist 内容 | 数据文件里**不再有 HTML**，全部 Markdown；换行即换行（不走 CommonMark 软换行），空行分段（迁移已完成，脚本已删除） |
| 内部名称 | 统一由开关控制：工具行 id、分类行 id、**链接的 `[r2] xxx` 路由标签**、plain 页的链接标签 |
| URL 组装 | IR 只带名字与两个根（`image_root` / `redirect_root`），链接、图标、路由 URL 由前端拼装；避免在数据里重复几百次前缀（`data/tool.json` 从 92 KB 降到约 77 KB） |
| 链接样式 | 全站链接（工具链接、页脚、侧栏正文）统一旧版暖色 `#ffe5be`，hover 0.35s 渐暗（`opacity: .75`），不再用下划线 |
| 图标 | 全部集中在 `src/components/Sprite.tsx`（路径取自旧 `fragment/icon.svg.html`，新增 settings）；页面只渲染一次 `<Sprite/>`，其余 `<Icon name=…/>` 通过 `<use>` 引用 |
| 图形页链接图标 | 用 sprite 里的 `link` / `download` SVG（旧版行为）；emoji 只保留在 plain 页 |
| 顶栏 | 品牌 + 视图切换在左，搜索/设置/首页三个图标成组靠右（`.actions`） |
| 页脚 | 固定在视口底部（不是内容之后）；「LDTools站点说明」；没有备案号时最后一个分隔点隐藏 |
| 数据投递 | 页面数据改为运行时 `fetch('/data/page.json')`，不再内联 `<script>`（省掉转义，HTML 从 101 KiB 降到 19 KiB） |
| 图标覆盖 | 遵循 handlist 的 `icon` 字段（如 `guide-*` 复用 `pctool` 的图标），修掉教程组图片 404 |
| 分类外链 | `返回主站` 等条目按 `<a href>` 渲染，新标签页打开 `//ldt.pc.wiki/` |
| 竖屏 | 侧边留白 28px、列间距 34px，分组之间不再贴在一起 |
| 磁贴板 | 顺序、分组、每块尺寸（`tile: small\|wide\|large`）只写在 `data/tool/major.handlist`；构建按"一列 4 行、组不跨列"自动分列，没有硬编码表，顺序和尺寸全部来自数据 |
| 磁贴基准尺寸 | `--u` 同时受宽高约束（`min(10vw-9px, (100vh-300px)/4)`，上限 128px），保证"一屏放得下就不出滚动条" |
| 类型检查 | `deno.json` 打开 `noUnusedLocals` / `noUnusedParameters`；`deno task check` 覆盖 `src` 与 `render.tsx`（builder 调用的 `deno bundle` 本身不做类型检查） |
| 顶栏 | 「主页 / 分类」，搜索图标、设置齿轮、返回首页（旧 `icon-home`） |
| 侧栏文本 | `data/tool/sides.handlist`（说明）与 `data/public/sides.handlist`（关于本站）渲染为侧栏 |
| 页脚 | 版权（@CarrotGeball / Berylsoft）+ 关于本站 / 站点说明 + ICP（按 hostname 运行时填充，同旧 `icpreg.ts`） |
| 首页按钮 | 顶栏右上角，旧 `icon-home` 图形，新标签页打开 `//ldt.pc.wiki/` |
| 构建 | 正式流程在 `builder/`：processor 作为库、lightningcss 压缩 CSS、`deno bundle` + `render.tsx` 生成页面、确定性 tar。旧的 Deno 构建与 mock 管线已删除；favicon 使用 CDN 的 64/512 png |
| tar 布局 | `data/public/build.handlist` 定义每个域名的一级目录：`page`（页面类型）/ `static`（复制到域名根目录的静态文件）/ `code`（css+js 组合）/ `data`（`/app/*.json` 运行时载荷，放在资产域名）；生产由 taroot 按域名路由，预览走 `/{域名}/...` 并改写链接 |
| 预览 | `builder` 的 `serve` binary：构建一次后把 tar 读进内存，轮询数据/前端源文件，用 `builder --stdout` 子进程重建；`/` 是 tar 内 HTML 的索引 |
| plain 页降级 | 三个开关的 `<input>` 与 `<label>` 成对出现在 `<body>` 开头，去掉 CSS 仍是可读文档 |
| 内部名称 | 图形页默认隐藏，设置菜单里开启（`html[data-internal]`）；plain 页保留开关且默认显示（供手工拼链接） |
| plain 开关 | 纯 CSS，用兄弟选择器 + 自绘复选框，不依赖 `:has()`，也不受系统配色影响 |
