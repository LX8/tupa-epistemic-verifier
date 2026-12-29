<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
<!-- SPDX-FileCopyrightText: 2026 Lx8 Labs (Alexei Ferreira) -->

# Tupã Epistemic Verifier（`tupa-epistemic-verifier` · 命令行工具 `tev`）— 中文说明

[English](../../README.md) · **中文** · [हिन्दी](./README.hi.md) · [Bahasa Indonesia](./README.id.md) · [日本語](./README.ja.md) · [行为准则 / Code of Conduct](../../CODE_OF_CONDUCT.md)

**一个完全开源、纯离线、零外部依赖的科学计算核验器与 Lean 4 形式化定理库（`AGPL-3.0-or-later` · 纯 Rust 与 WebAssembly · 零云端上传 · 无需 GPU）。**

> **在线零上传体验（无需注册）：**
> - **浏览器离线核验器（打开飞行模式也可运行）：** https://lx8labs.com/verifier/
> - **165 项通俗易懂的开放科学方案图谱：** https://lx8labs.com/solutions/（或镜像 https://lx8labs.pages.dev/solutions/）
> - **零基础入门指南（含中文界面）：** https://lx8labs.com/guide/
> - **12 项开放科学记录与永久 Zenodo DOI：** https://lx8labs.com/discoveries/

---

## 1. 用最简单的话来说：它能帮你做什么？

可以把 `tev` 想象成**数学、物理与工程安全规则的“离线拼写检查器”和“精密台秤”**。

无论是学生在课堂上学习、研究人员复现实验，还是工程师在部署前复核模型边界，最容易漏掉的并不是会直接崩溃的程序错误，而是**表面看起来完全正常、实则存在舍入偏差或假设遗漏的静默误差**。`tev` 直接在你的本机或浏览器内存中运行，帮助你独立复核每一步计算：

1. **快速检查 Lean 4 形式化证明（约 15 毫秒）：** 自动扫描 Lean 4 仓库，检查是否误留 `sorry`、未声明公理或隐藏跳过，并可直接接入 GitHub Actions CI。
2. **30 个自检确定性核验引擎（精确整数运算，无浮点漂移）：** 覆盖电网与热力学边界、气候与生态安全阈值、清洁能源、公共卫生与生物统计、蛋白质三维空间冲突检查、投票法定人数（PBFT `3f+1`）、预测校准（Brier 分数）、量子纠错与轨道安全等 **30 个领域**。
3. **533 / 533 合成故障注入自测（“谁来检查检查器？”）：** 运行 `tev check` 时，工具会主动向自身注入 **533 个合成测试错误**，验证全部 30 个引擎能够 100% 检出静默故障（$S_{\mathrm{Mayo}} = 1.0000$），并生成可离线复验的 SHA-256 / W3C RO-Crate 收据。
4. **864 条零公理 Lean 4.34.1 机器验证定理 & 165 项通俗开放科学方案（1,207 项核验）：** 每项方案均配有通俗解释、生活类比、离线复现命令和诚实的适用边界说明。
5. **零外部依赖、零隐私上传、和平民用定位：** `Cargo.toml` 的 `[dependencies]` 完全为空（100% 纯 Rust 标准库，0 处 `unsafe` 代码块），编译为 `< 420 KiB`（gzip）的 WebAssembly 模块，在低带宽或完全断网的学校电脑上也能顺畅运行；项目严格遵循和平民用与生命保护准则（参见 [`ETHICS.md`](../../ETHICS.md)）。

---

## 2. 30 秒本地快速开始

```bash
# 从开源代码编译并安装命令行工具 tev（纯 Rust 标准库，无需下载第三方依赖包）
cargo install --path .

# 运行全部 30 个引擎的 533 项合成故障注入自检
tev check

# 查看全部 165 项方案与机器清单摘要
tev manifest --json

# 扫描本地 Lean 4 证明目录
tev ./your-lean-project
```

也可直接访问 https://lx8labs.com/verifier/ 在浏览器中离线试用，完全无需安装。

---

## 3. 诚实的科学边界（必读）

真正的开放科学从不夸大结果。我们公开并严格保持以下边界：
- **0 / 6 项** 克雷千禧年大奖难题被宣称解决，**0 / 155 项** 开放前沿问题被宣称关闭。
- 所有数学、医疗统计、电力与工程模块**仅用于复核数学边界与教学科研辅助**，绝不替代持证临床医生或注册工程师的专业判断。
- 本仓库仅发布通用、公开的开放科学工具与证明（`AGPL-3.0-or-later` / `CC-BY-SA-4.0`），不包含任何闭源商业软件或个人隐私数据。

## 4. 开源社区与友善交流

欢迎来自亚洲及全球各地的老师、学生、科学家和开发者提交可复现的问题反馈、新测试用例或翻译改进！请共同遵守我们的 [行为准则 (`CODE_OF_CONDUCT.md`)](../../CODE_OF_CONDUCT.md)，保持平和、理性、互助的工程交流氛围。

- 机构合作与开放科学联系：`alexei@lx8labs.com`（Lx8 Labs · 柏林）
- 永久学术存档（CERN Zenodo DOI）：`10.5281/zenodo.24476043`
