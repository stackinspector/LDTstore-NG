# builder — 正式构建系统

以库形式调用 `../processor`，在内存里完成全部构建，最后只写出一个确定性 tar。
构建期间不落任何中间文件。

## 流水线

```
data/**.handlist
   │ processor::build()（库调用：校验 + 生成 IR）
   ▼
IR（内存）
   ├─ lightningcss 压缩 app.css / plain.css / classic.css
   ├─ deno bundle 生成 app.js（写进提供 code 的域名）
   └─ deno run frontend/render.tsx（preact-render-to-string）
            ↑ stdin: RenderInput（类型定义在 processor/src/ir.rs，ts-rs 生成到 types.ts）
            ↓ stdout: { 路径: HTML }
   ▼
tar（内存，排序 + 固定 mtime/mode/uid）→ build/dist.tar
```

## 命令

```bash
cd builder
cargo run --release -- build                 # -> ../build/dist.tar
cargo run --release -- build -o /tmp/x.tar   # 指定输出
cargo run --release -- build --stdout        # tar 走 stdout（serve 用）
cargo run --release --bin serve -- --port 8000
```

`serve`：

- 启动时构建一次，把 tar 读进内存；
- 轮询 `data/`、`frontend/src`、`frontend/render.tsx`、`frontend/deno.json`、`build/types.ts`、`static/`；
- 变更时用 `builder --stdout` 子进程重建（`serve` 与 `builder` 必须在同一目录，先 `cargo build --bins`）；
- 预览路径带域名：`/` 列出域名，`/tool.pc.wiki/` 解析到 `tool.pc.wiki/index.html`；
- 预览时把域名前缀补进根相对链接（`/data/...` → `/<domain>/data/...`），并把 tar 内域名之间的
  `//<domain>/` 改写为 `/<domain>/`；外部域名（`r.`、`s1.` 等）保持不变；支持 HEAD。

## 渲染协议

builder 与 `render.tsx` 之间没有手拼的 JSON：`RenderInput` / `RenderJob` /
`SiteRoots` 定义在 `processor/src/ir.rs`，`cargo test`（`deno task types`）把它们导出到
`build/types.ts`；builder 用同名的 Rust 类型序列化，SSR 脚本直接 `import type`。
`data/{tool,home}.json` 也直接序列化 `AppRuntime`，没有 `serde_json::Value` 中转。

## tar 内容

布局由 `data/public/build.handlist` 决定：**每个域名是 tar 里的一个一级目录**，生产环境由
taroot 读取并按域名路由。

```yaml
"tool.pc.wiki":
  page:            # 域名内的路径 -> 页面
    "index.html": tool
    "plain.html": tool-plain
  static:          # 从仓库根 static/ 复制到 <域名>/static/
    - error.html
    - robots.txt
"s0.ldt.pc.wiki":
  code:            # 代码组合：app -> /app.css + /app.js
    app: app
  data:            # 运行时载荷：app -> /app/home.json + /app/tool.json
    app: app
```

| 路径 | 来源 |
|---|---|
| `<domain>/<page path>` | `page` 映射：`home` / `tool` / `tool-plain` / `classic`，由 SSR 生成 |
| `<domain>/<name>` | `static` 列表，从 `<repo>/static/` 复制到域名**根目录** |
| `<domain>/<stem>.css` / `.js` | `code` 映射；目前只有 `app`，内容来自 lightningcss 与 `deno bundle` |
| `<domain>/<stem>/{home,tool}.json` | `data` 映射；app 页面运行时 fetch 的载荷 |

app 页面通过 `//<code 域名>/<stem>.css|js` 引用代码，通过
`//<data 域名>/<stem>/{home,tool}.json` 引用数据（当前都是 `//s0.ldt.pc.wiki/app/…`）。icpreg 用 `consts.handlist` 的域名表做**后缀匹配**
（沿用旧站 `icpreg.ts` 的规则），匹配不到就不输出备案号。

确定性：条目按路径排序，mode 0644、uid/gid 0；mtime 统一取**当前 HEAD 的提交时间**
（工作区干净时），这样同样的源码两次构建得到相同的 tar sha256。工作区有改动（含未跟踪
文件）或 git 不可用时，mtime 取当前时间——开发中的构建因此不可复现，这是刻意的。

## 构建期常量

- `REGISTRY = "pc.wiki"`：图形页烘焙的备案域名；classic 用 `ldtstore.com.cn`；
- 备案号表、`noscript` 文案与 `image_root` 来自 `data/public/consts.handlist`
  （IR 中的 `consts.json`；`image_root` 同时写进页面的 `page.image_root`）。

## 依赖

- `deno`（PATH 中，或 `DENO` 环境变量），npm 依赖已缓存在 `DENO_DIR`；
- `lightningcss`（Rust crate）。

## 尚未做

- 资源文件名的内容哈希（manifest）；
- 部署子命令与发布后自检。
