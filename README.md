# `allow_comments: false` is ignored by `CstRootNode::parse`

`src/main.rs` parses `[1] // 1` twice with `allow_comments: false`.
`parse_to_value` refuses it, `CstRootNode::parse` accepts it.

This repository supports a report to [dprint/jsonc-parser](https://github.com/dprint/jsonc-parser/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs the steps on a clean runner with jsonc-parser 0.34.2, pinned by checksum in the lock file.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
