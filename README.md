# ldstore-ng

LDTstore / LDTools 的下一代站点。

一条流水线，四段职责：

```
data/            内容（handlist，人工编写）
   ↓
processor/       内容编译器：校验、解析跨引用、产出归一化 IR（Rust，库 + CLI）
   ↓
frontend/        预渲染 + 岛屿（Deno + Preact 11，Preact 只管交互）
   ↓
builder/         编排（lightningcss / deno bundle / SSR）、确定性 tar、预览服务（Rust）
```

上一代实现在 `../ldtstore-homepage`（`stackinspector/ldtstore-homepage`），
其生产产物已冻结在 `../ldtstore-homepage/snapshot/` 作为对照基线。

## 现状

| 目录 | 状态 | 说明 |
|---|---|---|
| `data/` | ✅ | 8 个 handlist，已从旧 YAML 迁移并格式化（`.fmt.handlist`） |
| `frontend/` | ✅ | plain 页（0 字节脚本）+ 图形页（磁贴列 / 壁纸 / 所有应用 / 抽屉） |
| `processor/` | ✅ | handlist → 校验 → IR；库形式供 builder 调用，CLI 仍可单独跑 |
| `builder/` | ✅ | 内存流水线 + 确定性 tar + `serve`（watch / 从 tar 提供 HTTP） |
| `deploy/` | ⏳ | 未开始（Caddy / taroot / 上线检查单） |

## 前端

正式构建（Rust，见 `builder/README.md`）：

```bash
cd builder
cargo run --release -- build            # -> ../build/dist.tar（内存构建，只写 tar）
cargo run --release --bin serve -- --port 8000   # watch + 从 tar 提供预览
```

前端自身的检查与类型生成：

```bash
cd frontend
deno task types    # 由 processor/src/ir.rs 生成 ../build/types.ts（产物，不入库）
deno task check    # 类型检查
deno task lint
deno task fmt
```

`deno task build` / `deno task dev` 是早期没有 builder 时的临时实现，保留作对照；
正式流程以 `builder` 为准。构建默认读取 `frontend/mock/`（IR 样例），processor 的产物在
`build/ir/`（`IR_DIR=../build/ir/` 可让旧构建读它）。

对照旧版页面（内容不许丢）：

```bash
python3 frontend/tools/check-parity.py
```

`frontend/mock/*.json` 是在 data-processor 存在之前，从旧版产物反推出来的**内容 IR
（第一版）**：`content.json` + 每页的 `page.*.json`。它既是前端现在的输入，也是 data-processor
将来要产出的形状（`build/types.ts` 是对应的契约，由 processor 生成）。抽取过程中的半成品写在
`build/raw/`（gitignore），那只是逆向脚手架，**不是** processor 的输出格式。

## 约定

1. **不产生 `node_modules`**：依赖走 `npm:` 说明符 + `deno.lock`（含 integrity），
   不引入打包器；渲染用 `deno run`，需要浏览器产物时用 `deno bundle --platform browser`。
2. **页面尽量零 JS**：plain 页 0 字节脚本；图形页只在"岛屿"里水合。
3. **内容格式是 handlist**，不是 YAML/JSON；手写数据只进 `data/`。
4. **产物只从 `build/` 出**，`build/` 不进版本库。
5. **IR 要归一化**：URL 预先拼好、枚举带判别字段、有序结构用数组（详见生成的 `build/types.ts`）。
6. **可复现优先**：依赖锁定 commit/版本，构建产物的文件名用内容哈希。

## 文档

- [`docs/roadmap.md`](docs/roadmap.md)：阶段、待办、待决策事项（含"富文本链接语法"提醒）
