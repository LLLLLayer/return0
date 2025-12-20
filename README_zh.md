# return0

[English](./README.md) | 中文

## 目录结构

```
return0/
├─ Cargo.toml                — crate 元信息与依赖
├─ Cargo.lock                — 依赖锁定（bin crate 通常会有）
└─ src/
   ├─ main.rs                — 二进制入口（后续放 CLI 启动逻辑）
   ├─ lib.rs                 — 库入口，统一导出模块
   ├─ agent/                 — agent 核心：循环、状态与 prompt
   │  ├─ mod.rs              — agent 模块导出
   │  ├─ core.rs             — agent 主循环（LLM 对话、tool call、停止条件）
   │  ├─ execution.rs        — 执行结果结构（steps、状态、最终结果）
   │  ├─ prompt.rs           — system/user prompt 组装与上下文注入
   │  └─ state.rs            — 运行期状态（会话历史、step 状态等）
   ├─ config/                — 配置类型与解析相关（后续可加 loader）
   │  ├─ mod.rs              — config 模块导出
   │  └─ types.rs            — 配置类型（协议、模型参数、工具选择等）
   ├─ llm/                   — LLM 抽象与 provider 实现
   │  ├─ mod.rs              — llm 模块导出
   │  ├─ client.rs           — LLM client 抽象（统一 chat/stream 接口）
   │  ├─ message.rs          — LLM 消息/响应结构（tool calls、usage 等）
   │  └─ providers/          — 各 provider 的具体实现
   │     ├─ mod.rs           — providers 模块导出
   │     ├─ openai.rs        — OpenAI-compatible 实现（规划）
   │     └─ anthropic.rs     — Anthropic 实现（规划）
   ├─ output/                — 输出层抽象（CLI / 交互 UI 可共用）
   │  └─ mod.rs              — output 模块导出
   ├─ tools/                 — 工具协议与注册
   │  ├─ mod.rs              — tools 模块导出
   │  ├─ base.rs             — Tool/ToolCall/ToolResult 基础协议
   │  └─ registry.rs         — 工具注册与创建（按名称组装 executor）
   └─ trajectory/            — 轨迹记录（可对齐 trae-agent trajectory）
      ├─ mod.rs              — trajectory 模块导出
      ├─ entry.rs            — 轨迹条目结构
      └─ recorder.rs         — 轨迹录制与落盘
```

## 本地构建

```bash
cargo check
cargo run
```

