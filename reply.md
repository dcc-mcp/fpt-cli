fpt-cli 的规范体检整改已提交，等待 [PR #170](https://github.com/dcc-mcp/fpt-cli/pull/170) 审核合并。

- 官方 `dccmcp` 安装与启用路径已写入中英文 README 和 skill 安装参考；FPT 专用安装器保留为独立入口，旧式远程管道安装不再是主路径。
- 已补齐 MIT `LICENSE`；仓库 Topics 已包含 `dcc-mcp`、`mcp`、`model-context-protocol`、`ai-agents`。
- `skills/fpt-cli` 使用 OpenClaw `SKILL.md` 契约，不是 DCC-MCP gateway skill，因此 `tools.yaml` 不适用；该例外已在两版 README 中说明。
- 本仓没有 `dcc-mcp-core` 依赖，且为 Rust 项目，不涉及 Python 3.7 兼容变更。

验证：`docs_lint.py` 对本次三个文档零 finding；`git diff --check` 通过；本地 `vx just fmt-check`、`check`、`lint`、`test`、`package-skills` 全部通过。未等待 GitHub CI，合并前仍需完成常规审核门禁。
