# mock — 前端消费的内容 IR（v1）

这些文件是**前端唯一的数据来源**，也是 Rust `data-processor` 将来必须产出的形状。
现在由三步生成（`deno task mock`）：

```
snapshot/…/tool/{plain,index}.html     旧站产物（黄金快照）
        │  tools/extract-plain-mock.py ─┐
        │  tools/extract-tool-mock.py   ├─→ build/raw/*.json      （中间产物，gitignore）
        │                               │
        └──────── tools/shape.py ───────┴─→ mock/*.json           （本目录，提交入库）
```

> **这个目录就是 data-processor 的产出口径。**
两个页面共用一份 `assets/app.js`：`content.kind` 为 `tool` 或 `home`，决定外壳；其余字段同构。
> `build/raw/*.json` 是这次逆向旧站时的中间产物（旧的 `toc`/`sections`/`hero`/`all` 结构、
> 字符串里还带 HTML），只被 `tools/shape.py` 消费，processor 落地后即可删除。
> 前端类型由 `processor/src/ir.rs` 经 ts-rs 生成到 `ldtstore-ng/build/types.ts`
> （`cd processor && cargo test`，或 `deno task types`），不随仓库提交；handlist 的校验
> 用 `processor check`，schema 在内存里生成、不落盘。
> 构建通过 `IR_DIR` 选择来源（默认 `mock/`）；processor 落地后指向 `build/ir/` 即可。

## 文件职责

| 文件 | 内容 | 消费者 |
|---|---|---|
| `content.json` | 共享内容：列表、工具、搜索索引、侧栏文本 | 两个页面 + 岛 |
| `page.plain.json` | 简洁版版式（标题、说明块） | `src/pages/plain.tsx`（0 JS） |
| `page.tool.json` | LDTools 版式：磁贴板、分类页 tab、页脚 | `src/app/app.tsx` + 岛 |
| `page.home.json` | LDTstore 首页：磁贴板、侧栏（文字/磁贴）、页脚 | 同上（同一套 JS） |
| `page.classic.json` | 经典版页面（无 JS）：按钮、文本、折叠列表 | `src/pages/classic.tsx` |
| `consts.json` | 构建期常量：备案号表、`noscript` 文案 | `build.tsx`（不发给浏览器） |
| `page.classic.json` | classic 页：button / text / list 节点 + 页脚 | `src/pages/classic.tsx`（纯 HTML，0 脚本） |

## content.json

```jsonc
{
  "lists": {
    "group:cpu":      { "kind": "group", "title": "CPU工具", "single": false, "hidden": false,
                        "ids": ["cpuz", …],            // 主要归属，有序
                        "cross": ["aida64", …],        // 跨类别挂进本组
                        "cross_top": ["tbtool", …],    // 置顶的跨类别
                        "cross_notes": { "aida64": "**烤机相关说明**\n…" } },
    "group:non-index":{ "kind": "group", "title": "[隐藏的项目]（并没有）", "hidden": true, "ids": [], … },
    "category:hardware": { "kind": "category", "title": "综合工具", "ids": [ … ] }
  },

  "group_order": ["group:tbtool", …, "group:non-index"],   // 简洁版文档顺序，含 hidden

  "tools": {
    "cpuz": { "id": "cpuz", "title": "CPU-Z",
              "description_md": "…", "notice_md": null,
              "links": [ { "href": "//r.ldt.pc.wiki/r2/cpuz", "label_md": "官方网站",
                           "icon": "link", "route": "r2", "target": "cpuz" } ],
              "icon": "…/icon-tool/cpuz.webp",        // 可选，icon 覆盖
              "no_icon": true,                        // 可选，no_icon
              "link_layout": "tiles",                 // 可选：链接以 3 列磁贴矩阵呈现
              "tile_icon_type": "tool" }              //   图标取自 icon-tool/ 而非 icon/
  },

  "search": [ { "text": "CPU-Z", "tool": "cpuz" }, … ],    // 旧版「标题+关键词」索引
  "sides":  { "about": { "title": "关于本站", "text_md": "…" } }
}
```

约定：

1. **list 的键带类型前缀**（`group:` / `category:`），因为源数据里分组 id 与分类 id 共用一个命名空间
   （`info`、`benchmark`、`os-pe` 等都是两边都有）。
2. **`hidden` 是数据，不是名字**。隐藏组仍在 `group_order` 里：简洁版要为它渲染一节，
   图形页把它从磁贴板/抽屉里过滤掉，但它的工具仍进 `search`。
3. **`cross` / `cross_top` 是"边"**：挂在组上，`cross_notes` 也是按 (组, 工具) 存的。
4. 富文本一律 Markdown，字段名以 `_md` 结尾（见下）。

## Markdown 子集

| 语法 | 含义 |
|---|---|
| 空行 | 段落 |
| 换行 | 换行（对应旧版的 `<br>`） |
| `**粗体**` | 粗体 |
| `` `代码` `` | 行内代码 |
| `[文字](//r.ldt.pc.wiki/…)` | 外链（渲染时统一 `target="_blank"`） |
| `[📋](copy:ldtstore@126.com)` | **复制按钮**：渲染成 `<button data-copy>`，由岛上的委托监听复制；没有 JS 时退化成纯文本 |

用 `copy:` 这个自定义 scheme 是为了让复制按钮**本身就是合法 Markdown**，不需要 HTML 注入，
编辑器里也看得懂。

## page.plain.json

```jsonc
{ "title": "LDTools", "intro": { "title": "说明", "text_md": "…" } }
```

## page.tool.json

```jsonc
{
  "board": [ { "title": "关于", "tiles": [
      { "id": "…", "title": "…", "icon": "…", "size": "small|wide|large",
        "href": null, "action": { "kind": "tool", "target": "doc" } } ] } ],
  "views": { "tool": { "title": "工具部分", "groups": [ { "title": "硬件类", "items": [ … ] } ] },
             "link": { "title": "站内菜单", "groups": [ … ] } }
}
```

`board` 的组顺序、磁贴顺序和尺寸来自 `data/tool/major.handlist`（`tile:` 取 `small|wide|large`），
分列由前端 `src/lib/board.ts` 计算。

`templated_tiles`（handlist）：`template` 给 `tile`/`action`/`icon_type`/`kind`，`tiles` 是
"id 列表（无标题）"或"id→标题"。工具用它把**同一份 links** 渲染成磁贴矩阵（不再单独存一份 tiles）；
侧栏用它生成 `side.tiles`（图标 `icon/`，标题可空）。`kind: downloads` 会把 route 换成 `mirror`、图标换成 💾。

`action.kind`：`tool` → `lists["group:<target>"]`；`category` → `lists["category:<target>"]`；
`side` → `sides[target]`；`none` → 置灰；有 `href` 时直接跳转、忽略 action。

## page.classic.json

```jsonc
{
  "kind": "classic",
  "title": "LaodiTeachTips",
  "nodes": [
    { "type": "text", "text": "请访问我们的新域名 并更新收藏夹", "notice": true },
    { "type": "button", "target": "fw-old-home", "text": "主页 (ldt.pc.wiki)" },
    { "type": "list", "id": "x", "text": "展开", "content": [ { "type": "button", … } ] }
  ]
}
```

节点类型来自旧编译器 `ldtstore/build/build.ts`，两处**有意变更**（`src/types.ts` 与生成器都已落实）：

1. `text.footer` 从必填变成**可选**；
2. `list.content` 的类型是 `(ClassicButton | ClassicText)[]` —— **列表不能嵌套列表**；
   生成器遇到嵌套会以 `no recursive lists` 退出。

---

## 与 IR 的差距（下一步要补的）

- `search` 现在允许重复文本（数组），但还没有"同一工具多条关键词"的去重规则；
- `cross` 指向 `hidden` 组目前**没有校验**（旧版直接 panic），新处理器应报错；
- `page.*.json` 还没有覆盖 LDTstore 首页与 classic 页。
