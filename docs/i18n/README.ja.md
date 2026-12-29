<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
<!-- SPDX-FileCopyrightText: 2026 Lx8 Labs (Alexei Ferreira) -->

# Tupã Epistemic Verifier（`tupa-epistemic-verifier` · CLI `tev`）— 日本語ドキュメント

[English](../../README.md) · [中文](./README.zh.md) · [हिन्दी](./README.hi.md) · [Bahasa Indonesia](./README.id.md) · **日本語** · [行動規範 / Code of Conduct](../../CODE_OF_CONDUCT.md)

**外部クレート依存ゼロ・完全オフラインで動作するオープンソース科学検証ツールおよび Lean 4 形式証明パッケージ（`AGPL-3.0-or-later` · 純粋 Rust / WebAssembly · クラウド送信 0 KB · GPU 不要）。**

> **インストール不要・ブラウザでそのまま検証：**
> - **オフライン・ブラウザ検証ツール（機内モードでも動作）：** https://lx8labs.com/verifier/
> - **165 件のオープンサイエンス解決策アトラス（平易な解説付き）：** https://lx8labs.com/solutions/（ミラー：https://lx8labs.pages.dev/solutions/）
> - **はじめてのガイド：** https://lx8labs.com/guide/
> - **12 件の監査済みオープンサイエンス記録 & Zenodo DOI：** https://lx8labs.com/discoveries/

---

## 1. ひとことで言うと何をするツールか？

`tev` は、**数学・物理・安全設計の境界条件をオフラインで静かに再確認するための「精密な計算尺・スペルチェッカー」**です。

AI 支援や大規模シミュレーションでは、プログラムがクラッシュするエラーよりも、**一見正しく見えるまま静かに数値がずれるミス**こそが最も見落としやすい課題です。`tev` はクラウドへ一切データを送信せず、手元の PC やブラウザ内で決定論的な検証を行います。

1. **Lean 4 形式証明の高速チェック（約 15 ms）：** リポジトリ内の `sorry` や意図しない公理混入を自動検査し、GitHub Actions CI にもそのまま組み込めます。
2. **30 種類の自己検査済み決定論的エンジン（厳密整数演算）：** 電力系統・熱力学境界、気候・生態系制約、公衆衛生・生物統計、3D タンパク質立体衝突検証、ビザンチン合意クォーラム（PBFT `3f+1`）、予測校正（Brier スコア）、量子誤り訂正、軌道安全などを網羅します。
3. **533 / 533 合成故障注入セルフテスト（`tev check`）：** 検証器自身に 533 件の合成エラーを注入し、30 エンジンすべてで 100% 検出できることを確認した上で、オフライン検証可能な `SHA-256` / W3C RO-Crate 証跡を出力します。
4. **864 件の無公理 Lean 4.34.1 定理 & 165 件のソリューション（1,207 チェック）：** すべてに平易な解説・日常的な例え・オフライン再現手順・正直な適用限界を併記しています。
5. **外部依存ゼロ・長期保守性・平和的民生利用：** `Cargo.toml` の `[dependencies]` は完全に空（Rust 標準ライブラリのみ、`unsafe` ブロック 0 件）、WASM 出力は `< 420 KiB`（gzip）でサプライチェーンリスクを最小化し、平和的民生利用規約（[`ETHICS.md`](../../ETHICS.md)）を厳守します。

---

## 2. クイックスタート（30 秒）

```bash
cargo install --path .
tev check
tev manifest --json
tev ./your-lean-project
```

---

## 3. 誠実な科学的範囲（必ずご確認ください）
- クレイ数学研究所ミレニアム懸賞問題は **0 / 6 解決**、未解決カタログ問題も **0 / 155 解決** として厳格に明示しています。
- 医療・電力・工学モジュールは数学的境界条件の確認と教育研究支援のみを目的としており、有資格者の専門判断を代替するものではありません。
- コミュニティでは落ち着いた建設的な議論を大切にしています。詳細は [行動規範 (`CODE_OF_CONDUCT.md`)](../../CODE_OF_CONDUCT.md) をご覧ください。

オープンサイエンス・大学連携のお問い合わせ：`alexei@lx8labs.com`（Lx8 Labs · ベルリン）· Zenodo DOI：`10.5281/zenodo.24476043`
