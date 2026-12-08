# scripts — 仓库维护脚本

## redirect-check

检查 `redirect/{r,r2,mirror}` 重定向表与 handlist 中引用的重定向路径是否一致。

```bash
cargo run -p ldtstore-scripts --bin redirect-check            # 会就地注释未使用行
cargo run -p ldtstore-scripts --bin redirect-check -- --dry-run   # 只检查，不修改
```

规则（与 `caddy-http-redirector` 的 `parseTable` 一致）：

- 每行 `key target`，空白分隔；空行与 `#` 开头的行为注释；重复 key 报错；
- 表文件名（`r` / `r2` / `mirror`）就是 scope，请求路径为 `/{scope}/{key}`。

引用来源：

1. processor 生成的 IR：工具的 `links`（`route` + `target`）、磁贴/分类/侧栏的
   `r`/`r2`/`mirror` action、classic 按钮（固定 `r` scope）；
2. 所有 handlist 文本里的 `//r.ldt.pc.wiki/<scope>/<key>` URL（版权、说明、notice 等），
   host 取自 `consts.handlist` 的 `redirect_root`。

行为：

- handlist 引用但表里没有 → 打印 `dangling:` 及其来源，退出码 **1**；
- 表里有但 handlist 未引用 → 在该行行首加 `# `（`--dry-run` 时只打印 `would comment:`）；
- 无 dangling 时退出码 0。
