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
   ├─ deno bundle 生成 assets/app.js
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
- 轮询 `data/`、`frontend/src`、`frontend/render.tsx`、`frontend/deno.json`、`build/types.ts`；
- 变更时用 `builder --stdout` 子进程重建（`serve` 与 `builder` 必须在同一目录，先 `cargo build --bins`）；
- `GET /` 列出 tar 里的 HTML；`/tool/` 解析到 `tool/index.html`；支持 HEAD，`Cache-Control: no-store`。

## 渲染协议

builder 与 `render.tsx` 之间没有手拼的 JSON：`RenderInput` / `RenderJob` /
`SiteRoots` 定义在 `processor/src/ir.rs`，`cargo test`（`deno task types`）把它们导出到
`build/types.ts`；builder 用同名的 Rust 类型序列化，SSR 脚本直接 `import type`。
`data/{tool,home}.json` 也直接序列化 `AppRuntime`，没有 `serde_json::Value` 中转。

## tar 内容

| 路径 | 来源 |
|---|---|
| `assets/app.css` | lightningcss 压缩后的 `frontend/src/styles/app.css` |
| `assets/app.js` | `deno bundle --platform browser --minify src/pages/island-app.tsx` |
| `data/{tool,home}.json` | IR 的 `AppRuntime`（`content.kind` 判别），紧凑 JSON |
| `tool/index.html`、`home/index.html` | `AppPage` SSR；`-noreg` 变体不带备案号 |
| `plain.html` | `PlainPage` SSR（内联 CSS） |
| `classic/index.html` | `ClassicPage` SSR（内联 CSS，带 `ldtstore.com.cn` 备案号） |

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
