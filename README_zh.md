# DataPulse

[![CI](https://github.com/amanzingmonk/datapulse/actions/workflows/ci.yml/badge.svg)](https://github.com/amanzingmonk/datapulse/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

[English](README.md) | 简体中文

一个基于 **纯 Rust + egui** 构建的轻量、原生开源数据库管理工具——无 JVM、无 Electron/WebView，追求秒开启动、低内存占用与清晰的模块化架构。

> **当前状态：** 早期 MVP 骨架（`v0.1.0`）。已实现内置 SQLite 内存演示库、打开本地 `.db`/`.sqlite` 文件、Schema 结构浏览、实时 SQL 语法检查、Schema 感知补全建议及虚拟化结果表格。

## 核心特性

- **原生极致轻量**：纯 Rust 原生 GUI（[`eframe`](https://github.com/emilk/egui) / `egui`），告别 JVM 和浏览器内核的内存开销。
- **开箱即用**：启动即内置 SQLite 演示数据库（包含 `users`、`projects`、`deployments` 表和 `project_summary` 视图）。
- **清晰的工作空间分层**：拆分为数据库驱动层（`datapulse-core`）、SQL 分析与补全层（`datapulse-sql`）、桌面界面层（`datapulse-app`）。
- **实时 SQL 辅助**：基于 [`sqlparser`](https://github.com/apache/datafusion-sqlparser-rs) 的语法诊断，以及支持表名、`table.col` 和关键字的补全建议。
- **MIT 协议**：完全净室设计、代码开源，可自由学习与商用。

## 快速开始

### 环境要求

- Rust（Edition 2024，已在 `rustc 1.98.1` 验证）
- Linux 构建需要系统 GUI 开发依赖库（参考 `.github/workflows/ci.yml`）

### 运行桌面客户端

```bash
cargo run
```

### 运行检查与测试

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 项目结构

```text
datapulse/
├── Cargo.toml                  # Cargo 工作空间配置
├── crates/
│   ├── datapulse-core/         # 驱动抽象、数据模型、错误处理、SQLite 实现
│   ├── datapulse-sql/          # SQL 语法检查、语句拆分、Schema 感知补全
│   └── datapulse-app/          # 原生 egui 桌面界面
├── .github/
│   ├── workflows/ci.yml        # 多平台 CI（Ubuntu + Windows）
│   └── ISSUE_TEMPLATE/         # Issue 模板
├── AGENTS.md                   # 项目级 Agent 规范与 API 备忘
├── ARCHITECTURE.md             # 架构设计说明
├── CONTRIBUTING.md             # 贡献指南
└── ROADMAP.md                  # 后续迭代路线图与交接清单
```

## 路线图

完整的分阶段规划、技术选型建议与新会话交接清单见 [ROADMAP.md](ROADMAP.md)。

- [ ] **阶段 1**：异步查询执行（`tokio` + 通道）与慢查询取消
- [ ] **阶段 2**：原生 **PostgreSQL**、**MySQL / MariaDB** 驱动与连接管理
- [ ] **阶段 3**：基于 `tree-sitter` 的容错增量解析、别名级补全与独立 **SQL LSP**
- [ ] **阶段 4**：多标签工作区、查询历史、行内编辑、CSV/JSON 导出、SSH 隧道与可选 CJK 字体加载

## 参与贡献

欢迎提交 Issue 和 PR，请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
