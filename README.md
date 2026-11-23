# ldstore-ng

LDTstore / LDTools 的下一代站点。

一条流水线，四段职责：

```
data/            内容（handlist，人工编写）
   ↓
data-processor/  内容编译器：校验、解析跨引用、产出归一化 IR（Rust，待建）
   ↓
frontend/        预渲染 + 岛屿（Deno + Preact 11，Preact 只管交互）
   ↓
builder/         编排、打包成 tar、生成 manifest（Rust，待建）
```

上一代实现在 `../ldtstore-homepage`（`stackinspector/ldtstore-homepage`），
其生产产物已冻结在 `../ldtstore-homepage/snapshot/` 作为对照基线。

## 现状

| 目录 | 状态 | 说明 |
|---|---|---|
| `data/` | ✅ | 8 个 handlist，已从旧 YAML 迁移并格式化（`.fmt.handlist`） |
| `frontend/` | 🚧 | plain 页（0 字节脚本）+ 图形页 v1（磁贴列 / 壁纸 / 所有应用 / 抽屉） |
| `data-processor/` | ⏳ | 未开始，见 `docs/roadmap.md` |
| `builder/` | ⏳ | 未开始 |
| `deploy/` | ⏳ | 未开始（Caddy / taroot / 上线检查单） |

## 前端

```bash
cd frontend
deno task dev      # http://127.0.0.1:8000/
deno task build    # -> ../build/dist/plain.html
deno task check    # 类型检查
deno task lint
deno task fmt
```

对照旧版页面（内容不许丢）：

```bash
python3 frontend/tools/check-parity.py
```

`frontend/mock/plain.json` 是从旧版 `plain.html` 抽取的真实内容（见
`frontend/tools/extract-plain-mock.py`），用来在 data-processor 存在之前先把前端做出来。
它同时是 IR 的第一版草稿。

## 约定

1. **不产生 `node_modules`**：依赖走 `npm:` 说明符 + `deno.lock`（含 integrity），
   不引入打包器；渲染用 `deno run`，需要浏览器产物时用 `deno bundle --platform browser`。
2. **页面尽量零 JS**：plain 页 0 字节脚本；图形页只在"岛屿"里水合。
3. **内容格式是 handlist**，不是 YAML/JSON；手写数据只进 `data/`。
4. **产物只从 `build/` 出**，`build/` 不进版本库。
5. **IR 要归一化**：URL 预先拼好、枚举带判别字段、有序结构用数组（详见 `frontend/src/types.ts`）。
6. **可复现优先**：依赖锁定 commit/版本，构建产物的文件名用内容哈希。

## 文档

- [`docs/roadmap.md`](docs/roadmap.md)：阶段、待办、待决策事项（含"富文本链接语法"提醒）
