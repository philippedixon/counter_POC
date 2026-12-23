/-!
# The counter, top down

The parent theorem `counter_correct` is proved from the child lemmas.
A `sorry` would mark a child that is still unsolved; none remain.
-/

namespace Counter

/-- What the terminal can hand to the program. -/
inductive Key where
  | space
  | escape
  | other
  deriving DecidableEq, Repr

structure State where
  count : Nat
  escaped : Bool
  deriving DecidableEq, Repr

def goal : Nat := 3

def start : State := { count := 0, escaped := false }

/-- The program has ended: the count reached the goal, or escape was pressed. -/
def Ended (s : State) : Prop := s.count = goal ∨ s.escaped = true

instance (s : State) : Decidable (Ended s) :=
  inferInstanceAs (Decidable (_ ∨ _))

/-- Handle one key press. Once the program has ended, nothing changes. -/
def step (s : State) (k : Key) : State :=
  if Ended s then s
  else match k with
    | .space => { s with count := s.count + 1 }
    | .escape => { s with escaped := true }
    | .other => s

/-- Handle key presses in order. -/
def run (s : State) (keys : List Key) : State := keys.foldl step s

/-! ## Children -/

/-- Once ended, further keys change nothing. -/
theorem step_of_ended (s : State) (k : Key) (h : Ended s) : step s k = s := by
  simp [step, h]

/-- While running, space adds exactly one. -/
theorem step_space (s : State) (h : ¬ Ended s) :
    step s .space = { s with count := s.count + 1 } := by
  simp [step, h]

/-- Escape always leaves the program ended. -/
theorem step_escape (s : State) : Ended (step s .escape) := by
  unfold step; split
  · assumption
  · exact Or.inr rfl

/-- Any other key does nothing. -/
theorem step_other (s : State) : step s .other = s := by
  unfold step; split <;> rfl

/-- A key press never pushes the count past the goal. -/
theorem step_le_goal (s : State) (k : Key) (h : s.count ≤ goal) :
    (step s k).count ≤ goal := by
  unfold step; split
  · exact h
  · rename_i e
    have : s.count ≠ goal := fun g => e (Or.inl g)
    cases k <;> simp <;> omega

/-! ## Parent (proved from the children) -/

theorem run_of_ended (s : State) (keys : List Key) (h : Ended s) : run s keys = s := by
  induction keys with
  | nil => rfl
  | cons k ks ih =>
    show run (step s k) ks = s
    rw [step_of_ended s k h]
    exact ih

theorem run_le_goal (s : State) (keys : List Key) (h : s.count ≤ goal) :
    (run s keys).count ≤ goal := by
  induction keys generalizing s with
  | nil => exact h
  | cons k ks ih => exact ih (step s k) (step_le_goal s k h)

theorem run_ended_iff (s : State) (keys : List Key) (h : s.count ≤ goal) :
    Ended (run s keys) ↔
      Ended s ∨ Key.escape ∈ keys ∨ goal ≤ s.count + keys.count .space := by
  induction keys generalizing s with
  | nil =>
    simp only [run, List.foldl_nil, List.count_nil, List.not_mem_nil, false_or, Nat.add_zero]
    exact ⟨Or.inl, fun h' => h'.elim id fun g => Or.inl (Nat.le_antisymm h g)⟩
  | cons k ks ih =>
    by_cases e : Ended s
    · rw [run_of_ended s _ e]
      exact ⟨Or.inl, fun _ => e⟩
    · show Ended (run (step s k) ks) ↔ _
      cases k with
      | space =>
        rw [ih _ (step_le_goal s .space h), step_space s e]
        have : Ended { s with count := s.count + 1 } → goal ≤ s.count + 1 := by
          intro h'
          cases h' with
          | inl g => exact Nat.le_of_eq g.symm
          | inr g => exact absurd (Or.inr g) e
        simp only [List.mem_cons, List.count_cons_self, reduceCtorEq, false_or, e]
        constructor
        · rintro (g | g | g)
          · exact Or.inr (by have := this g; omega)
          · exact Or.inl g
          · exact Or.inr (by omega)
        · rintro (g | g)
          · exact Or.inr (Or.inl g)
          · exact Or.inr (Or.inr (by omega))
      | escape =>
        rw [run_of_ended _ _ (step_escape s)]
        simp [step_escape s]
      | other =>
        rw [step_other s, ih s h]
        simp

/-- Starting from zero, for any sequence of keys: the program has ended exactly
when escape was pressed or space was pressed at least three times, and the count
never goes past three. -/
theorem counter_correct (keys : List Key) :
    (Ended (run start keys) ↔ Key.escape ∈ keys ∨ 3 ≤ keys.count .space) ∧
      (run start keys).count ≤ 3 := by
  refine ⟨?_, run_le_goal start keys (by decide)⟩
  rw [run_ended_iff start keys (by decide)]
  simp [Ended, start, goal]

end Counter
