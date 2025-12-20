# return0

English | [中文](./README_zh.md)

## Layout

```
return0/
├─ Cargo.toml                — crate metadata and dependencies
├─ Cargo.lock                — dependency lockfile (common for bin crates)
└─ src/
   ├─ main.rs                — binary entrypoint (CLI bootstrapping later)
   ├─ lib.rs                 — library entrypoint and module exports
   ├─ agent/                 — agent core: loop, state, and prompt
   │  ├─ mod.rs              — agent module exports
   │  ├─ core.rs             — main loop (LLM chat, tool calls, stop conditions)
   │  ├─ execution.rs        — execution result (steps, state, final output)
   │  ├─ prompt.rs           — system/user prompt assembly and context injection
   │  └─ state.rs            — runtime state (conversation history, step state)
   ├─ config/                — config types and parsing surface (loader later)
   │  ├─ mod.rs              — config module exports
   │  └─ types.rs            — config types (protocols, model params, tool selection)
   ├─ llm/                   — LLM abstractions and provider implementations
   │  ├─ mod.rs              — llm module exports
   │  ├─ client.rs           — LLM client abstraction (chat/stream)
   │  ├─ message.rs          — LLM message/response types (tool calls, usage)
   │  └─ providers/          — concrete providers
   │     ├─ mod.rs           — providers module exports
   │     ├─ openai.rs        — OpenAI-compatible provider (planned)
   │     └─ anthropic.rs     — Anthropic provider (planned)
   ├─ output/                — output abstraction (CLI and interactive UI)
   │  └─ mod.rs              — output module exports
   ├─ tools/                 — tool protocol and registration
   │  ├─ mod.rs              — tools module exports
   │  ├─ base.rs             — Tool/ToolCall/ToolResult protocol
   │  └─ registry.rs         — tool registry and executor wiring
   └─ trajectory/            — trajectory recording (to align with trae-agent)
      ├─ mod.rs              — trajectory module exports
      ├─ entry.rs            — trajectory entry types
      └─ recorder.rs         — recorder and persistence
```

## Build

```bash
cargo check
cargo run
```
