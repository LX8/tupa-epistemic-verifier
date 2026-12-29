<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
<!-- SPDX-FileCopyrightText: 2026 Lx8 Labs (Alexei Ferreira) -->

# Tupã Epistemic Verifier (`tupa-epistemic-verifier` · CLI `tev`) — Panduan Bahasa Indonesia

[English](../../README.md) · [中文](./README.zh.md) · [हिन्दी](./README.hi.md) · **Bahasa Indonesia** · [日本語](./README.ja.md) · [Kode Etik / Code of Conduct](../../CODE_OF_CONDUCT.md)

**Alat verifikasi ilmiah sumber terbuka, 100% offline, dan tanpa ketergantungan eksternal beserta pustaka bukti formal Lean 4 (`AGPL-3.0-or-later` · Rust & WebAssembly murni · 0 unggahan cloud · tanpa login).**

> **Coba langsung di browser tanpa instalasi:**
> - **Verifikator Browser Offline (bekerja dalam mode pesawat):** https://lx8labs.com/verifier/
> - **Atlas 165 Solusi Sains Terbuka Bahasa Sederhana:** https://lx8labs.com/solutions/ (atau https://lx8labs.pages.dev/solutions/)
> - **Panduan Pemula:** https://lx8labs.com/guide/
> - **12 Catatan Sains Terbuka & Zenodo DOI:** https://lx8labs.com/discoveries/

---

## 1. Penjelasan Sederhana: Apa Manfaatnya?

Bayangkan `tev` sebagai **pemeriksa ejaan offline dan timbangan laboratorium presisi untuk matematika, sains, dan batas keselamatan teknik**.

Dirancang untuk siswa, guru, peneliti universitas, dan insinyur — termasuk di lingkungan dengan koneksi internet terbatas — `tev` berjalan lokal di laptop atau browser tanpa akun dan tanpa pelacakan:

1. **Pemeriksa Bukti Lean 4 (~15 ms):** Memindai proyek Lean 4 secara lokal untuk mendeteksi `sorry` atau celah asumsi yang terlewat.
2. **30 Mesin Verifikasi Deterministik (Bilangan Bulat Eksak):** Mencakup batas energi bersih & jaringan listrik, iklim & ekologi, kesehatan masyarakat & biostatistika, validasi struktur protein 3D, kuorum pemungutan suara jujur (PBFT `3f+1`), kalibrasi prakiraan (skor Brier), dan keselamatan AI.
3. **533 / 533 Uji Injeksi Kesalahan Sintetis (`tev check`):** Menguji dirinya sendiri dengan 533 kesalahan uji sintetis di seluruh 30 mesin untuk memastikan 100% kesalahan terdeteksi sebelum menyegel tanda terima `SHA-256`.
4. **864 Teorema Lean 4.34.1 Tanpa Aksioma Tambahan & 165 Solusi (1.207 Pemeriksaan):** Setiap kartu dilengkapi penjelasan bahasa sehari-hari, analogi nyata, dan batas ilmiah yang jujur.
5. **Ringan & Damai:** Ukuran WebAssembly `< 420 KiB` (gzip), nol dependensi pihak ketiga, dan berpegang teguh pada prinsip damai sipil ([`ETHICS.md`](../../ETHICS.md)).

---

## 2. Mulai Cepat (30 Detik)

```bash
cargo install --path .
tev check
tev manifest --json
```

---

## 3. Batas Ilmiah yang Jujur
- **0 / 6** Masalah Milenium Clay diklaim terpecahkan; **0 / 155** pertanyaan ilmiah terbuka tetap ditandai terbuka.
- Modul medis, energi, dan teknik hanya memverifikasi batas matematis untuk pendidikan dan penelitian — bukan pengganti penilaian profesional berlisensi.
- Mohon ikuti [Kode Etik (`CODE_OF_CONDUCT.md`)](../../CODE_OF_CONDUCT.md) agar diskusi komunitas tetap tenang, ramah, dan konstruktif.

Kontak sains terbuka: `alexei@lx8labs.com` · Zenodo DOI: `10.5281/zenodo.24476043`
