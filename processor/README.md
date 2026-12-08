# ldtstore-data-processor

把 `ldtstore-ng/data/**/*.handlist` 编译成前端消费的内容 IR（`content.json` +
每页一份 `page.*.json`）。正式构建由 `builder/` 以库形式调用本 crate，IR 只在内存里存在；
CLI 写出的 `build/ir/*.json` 只用于调试与人工检查。

```
data/*.handlist ──► processor（库） ──► IR（内存） ──► builder ──► dist.tar
                        │
                        └─ CLI 时可写 build/ir/*.json
```

## 类型来源（唯一的）

| 位置 | 内容 | 派生 |
|---|---|---|
| `src/model.rs` | handlist 的输入模型（serde + schemars） | 校验时在内存里生成 schema（不落盘） |
| `src/ir.rs` | 内容 IR + builder/SSR 协议（`RenderInput` / `RenderJob` / `SiteRoots`） | `ldtstore-ng/build/types.ts`（构建产物目录） |
| `src/public.rs` | 两侧共用的词汇表（目前是 `TileSize`） | 同时进入 schema 与 `types.ts` |
| `src/consts.rs` | 运行时共享配置（`OnceLock<Consts>`，启动时初始化一次） | 构建器通过 `shared::*` 直接读取，不再逐层传参 |

尺寸、动作、镜像状态、图标类型等都是 Rust 枚举（`TileSize` / `TileAction` /
`MirrorType` / `IconType` / `TemplateKind`），schema 里因此是字符串枚举，
手写数据写错枚举值会被 `handlist check --schema` 直接拒绝。

`website` / `websites` 的链接类型是整数枚举（`serde_repr`，`1` 官方 / `2` 首发 /
`3` 网页 / `4` 非官方），`schemars` 默认会把枚举写成字符串，所以这里手写了
`JsonSchema`，让 schema 里是 `{"type": "integer", "enum": [1,2,3,4]}`。

```bash
cd ldtstore-ng/processor
cargo run --release -- check      # schema + 跨文件引用校验，失败时给出准确位置
cargo test                        # 导出 build/types.ts（路径见 .cargo/config.toml）
```

JSON Schema 与 TypeScript 类型都不再手写：改 Rust 结构体 → 重新生成即可。
schema 默认不落盘；确实需要文件时用 `schema <dir>` 子命令，目录必须显式给出。

## 库形式

`processor` 同时是库：`ldtstore_data_processor::build(data)` 在内存里返回
`Output { tool, home, classic, plain, consts }`，`check(data)` 只做校验。
`builder/` 直接以 path 依赖调用它；`ldtstore-data-processor` 二进制只是把同一份
`Output` 写成 JSON（`build/ir/`）供旧前端构建对照。

## 用法

```bash
cd ldtstore-ng/processor
cargo run --release                        # build（无子命令时的默认行为）
cargo run --release -- build -d <data> -o <out>   # 指定目录
cargo run --release -- check               # 校验数据
cargo run --release -- schema <dir>        # 需要 schema 文件时显式输出
```

CLI 用 `argh` 定义（`Args` / `Command` 的 `FromArgs` 派生），`--help` 即用法说明。

## 错误报告

`check` 和 `build` 走同一套校验，**build 在写任何文件之前先校验**，所以坏数据不会以
panic 或半成品的形式出现。每条问题都带文件、行列和源码片段：

```
data/tool/tools.handlist:2:7: missing required field `title` (at /0/list/0)
 2 |     - name: tbtool
   |       ^
data/tool/tools.handlist:3:7: unknown field `titel` (at /0/list/0/titel)
 3 |       titel: 图吧工具箱
   |       ^
data/tool/major.handlist:13:13: `tool` target `nope` is not a tool group
 13 |       name: nope
    |             ^
error: 3 problems
```

校验分三层：

1. **语法**（handlist 解析器）：行列 + 提示；
2. **结构**（schemars 生成的 schema）：类型、枚举、必填、未知字段；
3. **引用**（`src/validate.rs`）：重复的工具/组名、`cross`/`cross_notice` 指向的组、
   `side`/`tool`/`category` 目标是否存在、`path`/`subdomain` 动作是否带对应字段、
   模板磁贴的动作是否只依赖 id。

未知字段会直接报错（`#[serde(deny_unknown_fields)]`），拼错字段名不会再被静默忽略。

`handlist` 不打算发布到 crates.io，因此依赖**锁定到具体 commit**：

```toml
handlist = { git = "https://github.com/Berylsoft/handlist", rev = "23d0b60" }
```

`Cargo.lock` 里记录了完整的 commit hash（`23d0b60f39e8…`），构建可复现。升级 handlist 时
改 `rev` 并重新生成 lock 即可（首次构建需要能访问 GitHub）。

## 输入 → 输出

| 输入 | 输出字段 |
|---|---|
| `tool/tools.handlist` | `content.json`：`lists`、`group_order`、`tools`、`search` |
| `tool/sides.handlist` + `public/sides.handlist` | `content.json.sides` |
| `public/consts.handlist` | 版权、`image_root`（favicon/logo/壁纸前缀）、URL 前缀（`icon`/`tool_icon`/`r`/`r2`/`mirror`）、链接标题、镜像标题、备案号表（`icpreg`）、`noscript` 文案；后两项同时输出到 `consts.json` 供构建使用 |
| `public/footer.handlist` | 各页共用的页脚条目 |
| `pages/tool.handlist` / `pages/home.handlist` | 页面标题（`page` / `bar`）与页面专属页脚条目 |
| `tool/major.handlist` | `page.tool.json.board` |
| `tool/category.handlist` | `page.tool.json.views` |
| `home/major.handlist` | `page.home.json.board` |
| `home/sides.handlist` + `public/sides.handlist` | `page.home.json.sides` |
| `legacy/classic.handlist` | `page.classic.json.nodes`（标题暂用默认值，classic 还没有 page 配置） |
| `pages/tool-plain.handlist` | `page.plain.json` |
| `public/consts.handlist`（`icpreg` / `noscript`） | `consts.json`（构建期常量，不发给浏览器） |
| `public/build.handlist` | tar 的域名目录布局（`page` / `static` / `code` / `data`），交给 builder，不产生 IR 文件 |

## 与旧 codegen 的逻辑对照

旧实现见 `ldtstore-homepage/codegen/codegen.rs`（`tool_groups` / `tool_links` /
`tool` / `tools_plain` / `classic`）。

| 旧逻辑 | 现在 |
|---|---|
| `tool_groups()`：组的 `single = 无 name 且 list 长度 1`，`title` 缺省用唯一工具的标题 | `groups()`，一致 |
| `tool.no_icon.or(group.no_icon)` | 组级 `no_icon` 传给组内全部工具（`doc` 组即如此） |
| `index` 排除 `non-index`，`all` 仍包含 | **有意改变**：隐藏组进入 `lists` 并带 `hidden: true`，同时保留在 `group_order`；前端图形页过滤、简洁版照常渲染（修掉旧版死锚点） |
| `cross` / `cross_top` 第二遍按目标组回填 | 同样第二遍按目标组回填，顺序 = 组顺序 × 组内工具顺序 |
| `cross_notice`：工具级 map + 组级标题 | `**组标题**\n工具正文`（与旧简洁版渲染一致） |
| `category`：从 tab 磁贴的 `action: category` 取标题，成员来自工具的 `category` | 一致；类别按 id 排序（旧实现是 ordered/BTree map，输出已排序） |
| `all` 搜索索引 = `title + keywords` | 一致，按文本排序；旧版重复键会 panic，新版保留重复（见"待定"） |
| `tool_links()`：`website`→`r2/{name}`、`websites`→`r2/{name}-{key}`、`downloads`→`r2/{name}-d-{key}`、`mirror`→`mirror/{name}`、`mirrors`→`mirror/{name}-{key}`；图标 link/download | 一致；`websites` 的值可以是数字（1 官方 / 2 首发 / 3 网页 / 4 非官方，旧版输出 HTML，现在输出 `**非官方**页面` 的 Markdown） |
| `websites_tile` + template | 改成 `templated_tiles`：`kind: websites\|downloads` 决定 `r2`/`mirror` 与图标，`icon_type: tool` 决定图标取自 `icon-tool/`；目标的命名规则是 `{工具}-{id}`（与旧的 `drv-intel` 一致）。工具侧只产出**一份 links** + `link_layout: tiles`，不再另存磁贴数组 |
| `tool()` 的图标：`icon` 覆盖，否则用 name | 一致（`icon-tool/{icon or name}.webp`） |
| `classic()`：button/text/list，`onclick="detail()"` | 类型一致；列表改 `<details>`；`text.footer` 改为可选，列表禁止嵌套（类型与生成器双重约束） |
| 简洁版章节来自 `index`、目录来自 `groups` | 前端改为两者都从 `group_order` 派生（隐藏组的目录项不再指向空章节） |

## 有意的差异

1. **隐藏组是一等公民**：`lists` 带 `hidden` 字段，`group_order` 包含它。
2. **磁贴矩阵不再复制链接**：`templated_tiles` 只生成 `links` + `link_layout`。
3. **`text.footer` 可选**、**列表不可嵌套**（对比 `ldtstore/build/build.ts` 的原始类型）。
4. 简单版页面配置移入 `data/pages/tool-plain.handlist`（旧版从旧 HTML 里提取）。

## 移除的旧字段

- **`columns`**（工具级布尔）：旧 codegen 用它给链接容器加 `tool-links-columns`，
  把链接多的工具（如 Cinebench）排成两列。现在每条链接都会显示内部名称
  （`[r2] target`），两列排不下，前端也没有移植该样式，因此字段从 handlist 与
  `model::Tool` 中一并删除（`Cargo.lock`/schema 随之更新）。

## Rust 约定

- `&str` / `Cow<str>` 转 `String` 一律用 `to_owned()`；`to_string()` 只用于非字符串类型
  （错误、数字等）。`&&str` 用 `.copied()` / `.as_str()` / `(*s).to_owned()` 消掉。
- 能借用就不克隆：中间结果返回 `&str`（如 `website_label`、`template_tiles`、
  `shared::link_label`），只在写入 IR 结构体时才 `to_owned()`；参数尽量用 `&[T]`
  而不是 `&Vec<T>`。

## 页面配置

`data/pages/*.handlist` 的形状：

```yaml
title:                 # page: 文档标题；bar: 页面上的标题文字
  page: LDTools - LaodiTeachTips
  bar: LDTools
footer:                # 追加在 shared footer 之后（home 没有这一项）
  - text: LDTools站点说明
    action: side       # side -> side 面板；href -> 普通链接
    target: ldtools-about
```

`icpreg.table` 的键是域名，handlist 的键里不能直接出现 `.`，需要加引号
（`"pc.wiki": 鲁ICP备…`）。

`plain` 的配置形状相同：`title`（page/bar）+ `intro`（title/text），
`page` 直接作为文档标题，`bar` 作为页面上的标题，不再由前端拼接后缀。

## 待定 / 未实现

- `downloads_groups`（分组下载）未实现——当前数据没有用到；需要 IR 增加"分组"概念。
- 搜索索引重复文本：旧版 panic，新版保留。
- 数据修正：`category.handlist` 里 `drv` 原本是 `action: side`（旧站 `side('drv')` 是死点击，
  `drv` 实际是工具组），已改为 `action: tool`；分类项上未使用的 `keyword` 字段已删除。
- `mirror` 的 active/locked/synced 只判断"是否存在"，与旧版一致。
- 已移除 `columns`（见上节）。

## 验证

- 13 个 handlist 文件通过 schema 与引用校验（`cargo run --release -- check`）；
- `builder` 从同一份 IR 产出 tar（`builder build`），页面与数据都来自它；
- 类型由 `cargo test` 导出到 `build/types.ts`。

```bash
cd ldtstore-ng/processor && cargo run --release -- check
cd ../builder && cargo run --release -- build
```
