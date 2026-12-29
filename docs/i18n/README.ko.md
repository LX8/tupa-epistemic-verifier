<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
<!-- SPDX-FileCopyrightText: 2026 Lx8 Labs (Alexei Ferreira) -->

# Tupã Epistemic Verifier (`tupa-epistemic-verifier` · CLI `tev`) — 한국어 문서

[English](../../README.md) · [中文](./README.zh.md) · [हिन्दी](./README.hi.md) · [Bahasa Indonesia](./README.id.md) · [日本語](./README.ja.md) · **한국어** · [행동 강령 / Code of Conduct](../../CODE_OF_CONDUCT.md)

**외부 크레이트 의존성 제로·완전 오프라인 오픈소스 과학 검증기 및 Lean 4 형식 증명 패키지 (`AGPL-3.0-or-later` · 순수 Rust / WebAssembly · 클라우드 전송 0 KB · GPU 불필요).**

> **설치 없이 브라우저에서 바로 체험:**
> - **오프라인 브라우저 검증기 (비행기 모드에서도 작동):** https://lx8labs.com/verifier/
> - **165개 오픈사이언스 솔루션 아틀라스 (쉬운 설명 포함):** https://lx8labs.com/solutions/ (미러: https://lx8labs.pages.dev/solutions/)
> - **처음 시작하는 분을 위한 가이드:** https://lx8labs.com/guide/
> - **12개 감사 완료 오픈사이언스 기록 & Zenodo DOI:** https://lx8labs.com/discoveries/

---

## 1. 한눈에 보기 — 이 도구는 무엇을 하나요?

`tev`는 **수학·물리·안전 공학의 경계 조건을 오프라인에서 조용하고 정확하게 재검증하는 정밀 계산기이자 맞춤법 검사기**입니다.

AI 지원 코드나 대규모 시뮬레이션에서는 프로그램이 멈추는 오류보다 **겉보기에는 정상처럼 통과하면서 조용히 수치가 어긋나는 오류**를 찾아내기 어렵습니다. `tev`는 외부 서버로 데이터를 전혀 보내지 않고 사용자의 PC나 브라우저에서 결정론적으로 검증합니다.

1. **Lean 4 형식 증명 고속 감사 (~15 ms):** 저장소 내 `sorry` 또는 의도치 않은 공리(axiom) 유입을 자동 탐지하며 GitHub Actions CI에 바로 연동할 수 있습니다.
2. **30개 자체 검증 결정론적 엔진 (정확한 정수 연산):** 전력망·열역학 경계, 기후·생태 제약, 공중보건·생물통계, 3D 단백질 입체 충돌 검사, 비잔틴 합의 정족수(PBFT `3f+1`), 예측 보정(Brier 점수), 양자 오류 정정, 궤도 안전 등을 다룹니다.
3. **533 / 533 합성 결함 주입 자체 테스트 (`tev check`):** 검증기 자체에 533건의 합성 오류를 주입해 30개 엔진 모두 100% 탐지함을 확인한 뒤, 오프라인으로 검증 가능한 `SHA-256` / W3C RO-Crate 증적을 생성합니다.
4. **864개 무공리 Lean 4.34.1 정리 & 165개 솔루션 (1,207개 검사):** 모든 항목에 쉬운 설명, 일상 비유, 오프라인 재현 명령어, 정직한 적용 한계가 함께 제공됩니다.
5. **외부 의존성 제로·장기 유지보수·평화적 민간 연구:** `Cargo.toml`의 `[dependencies]`가 완전히 비어 있으며(Rust 표준 라이브러리만 사용, `unsafe` 0건), WASM 번들은 `< 420 KiB`(gzip)로 공급망 위험을 최소화하고 평화적 민간 이용 규약([`ETHICS.md`](../../ETHICS.md))을 준수합니다.

---

## 2. 빠른 시작 (30초)

```bash
cargo install --path .
tev check
tev manifest --json
tev ./your-lean-project
```

---

## 3. 정직한 과학적 범위
- 클레이 수학연구소 밀레니엄 난제는 **0 / 6 해결**, 미해결 카탈로그 문제도 **0 / 155 해결**로 명확히 표기합니다.
- 의료·전력·공학 모듈은 수학적 경계 조건 확인 및 연구·교육용 도구이며, 면허를 가진 전문가의 판단을 대체하지 않습니다.
- 차분하고 건설적인 기술 토론을 지향합니다. 자세한 내용은 [행동 강령 (`CODE_OF_CONDUCT.md`)](../../CODE_OF_CONDUCT.md)을 참고해 주세요.

오픈사이언스·대학 협력 문의: `alexei@lx8labs.com` (Lx8 Labs · 베를린) · Zenodo DOI: `10.5281/zenodo.24476043`
