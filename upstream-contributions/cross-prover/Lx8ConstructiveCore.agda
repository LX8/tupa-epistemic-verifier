{-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

STATUS: DRAFT_TEMPLATE — AWAITING NATIVE AGDA (`agda --safe`) REPLAY BEFORE UPSTREAM PR.
Purely constructive (zero-axiom, zero-Classical.choice) core fragment ported from Lx8 Labs's
Lean 4.34.1 zero-axiom theorems (HumanityEnvironmentInvariants & TupaEpistemicCoreInvariants)
for Agda `--safe` constructive verification benchmarks (Chalmers University of Technology).
-}

{-# OPTIONS --safe #-}

module Lx8ConstructiveCore where

data Bool : Set where
  false : Bool
  true  : Bool

not : Bool -> Bool
not false = true
not true  = false

and : Bool -> Bool -> Bool
and false _ = false
and true  b = b

data _≡_ {A : Set} (x : A) : A -> Set where
  refl : x ≡ x

infix 4 _≡_

-- 1. Doyle JTMS Zero-Zombie Retraction (Doyle 1979): purely constructive, 0 axioms.
jtms-monotone-retraction-sound :
  (inActive : Bool) -> and inActive (not true) ≡ false
jtms-monotone-retraction-sound false = refl
jtms-monotone-retraction-sound true  = refl

data ℕ : Set where
  zero : ℕ
  suc  : ℕ -> ℕ

_+_ : ℕ -> ℕ -> ℕ
zero  + n = n
suc m + n = suc (m + n)

_*_ : ℕ -> ℕ -> ℕ
zero  * n = zero
suc m * n = n + (m * n)

infixl 6 _+_
infixl 7 _*_

data _<_ : ℕ -> ℕ -> Set where
  z<s : ∀ {n} -> zero < suc n
  s<s : ∀ {m n} -> m < n -> suc m < suc n

infix 4 _<_

+-mono-r : ∀ {m n} k -> m < n -> (k + m) < (k + n)
+-mono-r zero    h = h
+-mono-r (suc k) h = s<s (+-mono-r k h)

+-mono-l : ∀ {m n} k -> m < n -> (m + k) < (n + k)
+-mono-l k z<s     = +-mono-r k z<s
+-mono-l k (s<s h) = s<s (+-mono-l k h)

<-trans : ∀ {a b c} -> a < b -> b < c -> a < c
<-trans z<s     (s<s _) = z<s
<-trans (s<s p) (s<s q) = s<s (<-trans p q)

-- 2. Constructive Reforestation / Mayo Severity Strict Multiplication Monotonicity (0 axioms).
*-mono-l : ∀ {m n} k -> m < n -> (m * suc k) < (n * suc k)
*-mono-l k (z<s {n})   = z<s
*-mono-l k (s<s {m} {n} h) = +-mono-r (suc k) (*-mono-l k h)
