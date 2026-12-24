/-!
# The counter, top down

The parent theorems, `counter_correct` and `hold_counts_once`, are proved from
the child lemmas. A `sorry` would mark a child that is still unsolved; none remain.
-/

namespace Counter

/-- What the terminal can hand to the program. A held space bar arrives as
`space` again and again, with no `release` in between. -/
inductive Key where
  | space
  | release
  | escape
  | interrupt
  | other
  deriving DecidableEq, Repr

structure State where
  count : Nat
  /-- The space bar is down. -/
  held : Bool
  escaped : Bool
  /-- Ctrl+C was pressed. -/
  interrupted : Bool
  deriving DecidableEq, Repr

def goal : Nat := 3

def start : State := { count := 0, held := false, escaped := false, interrupted := false }

/-- The program has ended: the count reached the goal, or escape or Ctrl+C was pressed. -/
def Ended (s : State) : Prop := s.count = goal ∨ s.escaped = true ∨ s.interrupted = true

instance (s : State) : Decidable (Ended s) :=
  inferInstanceAs (Decidable (_ ∨ _ ∨ _))

/-- Handle one key event. Once the program has ended, nothing changes. -/
def step (s : State) (k : Key) : State :=
  if Ended s then s
  else match k with
    | .space => if s.held then s else { s with count := s.count + 1, held := true }
    | .release => { s with held := false }
    | .escape => { s with escaped := true }
    | .interrupt => { s with interrupted := true }
    | .other => s

/-- Handle key events in order. -/
def run (s : State) (keys : List Key) : State := keys.foldl step s

/-- How many separate times the space bar goes down, given whether it is down already. -/
def presses (held : Bool) : List Key → Nat
  | [] => 0
  | .space :: ks => (if held then 0 else 1) + presses true ks
  | .release :: ks => presses false ks
  | _ :: ks => presses held ks

/-! ## Children -/

/-- Once ended, further keys change nothing. -/
theorem step_of_ended (s : State) (k : Key) (h : Ended s) : step s k = s := by
  simp [step, h]

/-- While running, pressing space adds exactly one. -/
theorem step_space (s : State) (h : ¬ Ended s) (up : s.held = false) :
    step s .space = { s with count := s.count + 1, held := true } := by
  simp [step, h, up]

/-- While space is held, its repeats change nothing. -/
theorem step_space_held (s : State) (down : s.held = true) : step s .space = s := by
  by_cases e : Ended s <;> simp [step, e, down]

/-- While running, letting go of space only records that it is up. -/
theorem step_release (s : State) (h : ¬ Ended s) :
    step s .release = { s with held := false } := by
  simp [step, h]

/-- Escape always leaves the program ended. -/
theorem step_escape (s : State) : Ended (step s .escape) := by
  unfold step; split
  · assumption
  · exact Or.inr (Or.inl rfl)

/-- Ctrl+C always leaves the program ended. -/
theorem step_interrupt (s : State) : Ended (step s .interrupt) := by
  unfold step; split
  · assumption
  · exact Or.inr (Or.inr rfl)

/-- Any other key does nothing. -/
theorem step_other (s : State) : step s .other = s := by
  unfold step; split <;> rfl

/-- A key event never pushes the count past the goal. -/
theorem step_le_goal (s : State) (k : Key) (h : s.count ≤ goal) :
    (step s k).count ≤ goal := by
  unfold step; split
  · exact h
  · rename_i e
    have : s.count ≠ goal := fun g => e (Or.inl g)
    cases k <;> simp <;> first | omega | (split <;> (try simp) <;> omega)

/-! ## Parents (proved from the children) -/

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
      Ended s ∨ Key.escape ∈ keys ∨ Key.interrupt ∈ keys ∨
        goal ≤ s.count + presses s.held keys := by
  induction keys generalizing s with
  | nil =>
    simp only [run, List.foldl_nil, presses, List.not_mem_nil, false_or, Nat.add_zero]
    exact ⟨Or.inl, fun h' => h'.elim id fun g => Or.inl (Nat.le_antisymm h g)⟩
  | cons k ks ih =>
    by_cases e : Ended s
    · rw [run_of_ended s _ e]
      exact ⟨Or.inl, fun _ => e⟩
    · show Ended (run (step s k) ks) ↔ _
      cases k with
      | space =>
        cases up : s.held with
        | true =>
          rw [step_space_held s up, ih s h]
          simp [presses, up]
        | false =>
          rw [ih _ (step_le_goal s .space h), step_space s e up]
          have : Ended { s with count := s.count + 1, held := true } → goal ≤ s.count + 1 := by
            intro h'
            cases h' with
            | inl g => exact Nat.le_of_eq g.symm
            | inr g => exact absurd (Or.inr g) e
          simp only [List.mem_cons, presses, reduceCtorEq, false_or, e, Bool.false_eq_true,
            if_false]
          constructor
          · rintro (g | g | g | g)
            · exact Or.inr (Or.inr (by have := this g; omega))
            · exact Or.inl g
            · exact Or.inr (Or.inl g)
            · exact Or.inr (Or.inr (by omega))
          · rintro (g | g | g)
            · exact Or.inr (Or.inl g)
            · exact Or.inr (Or.inr (Or.inl g))
            · exact Or.inr (Or.inr (Or.inr (by omega)))
      | release =>
        have same : Ended { s with held := false } ↔ Ended s := Iff.rfl
        rw [step_release s e, ih { s with held := false } h, same]
        simp [presses]
      | escape =>
        rw [run_of_ended _ _ (step_escape s)]
        simp [step_escape s]
      | interrupt =>
        rw [run_of_ended _ _ (step_interrupt s)]
        simp [step_interrupt s]
      | other =>
        rw [step_other s, ih s h]
        simp [presses]

/-- Starting from zero, for any sequence of key events: the program has ended
exactly when escape or Ctrl+C was pressed or the space bar went down at least
three separate times, and the count never goes past three. -/
theorem counter_correct (keys : List Key) :
    (Ended (run start keys) ↔
      Key.escape ∈ keys ∨ Key.interrupt ∈ keys ∨ 3 ≤ presses false keys) ∧
      (run start keys).count ≤ 3 := by
  refine ⟨?_, run_le_goal start keys (by decide)⟩
  rw [run_ended_iff start keys (by decide)]
  simp [Ended, start, goal]

/-- However long space is held (`n` repeats after the first press), the result
is the same as one press. -/
theorem hold_counts_once (s : State) (n : Nat) :
    run s (.space :: List.replicate n .space) = step s .space := by
  show run (step s .space) (List.replicate n .space) = step s .space
  have fixed : step (step s .space) .space = step s .space := by
    by_cases e : Ended s
    · simp only [step_of_ended s _ e]
    · cases up : s.held with
      | true => simp only [step_space_held s up]
      | false => exact step_space_held _ (by rw [step_space s e up])
  induction n with
  | zero => rfl
  | succ n ih =>
    show run (step (step s .space) .space) (List.replicate n .space) = _
    rw [fixed]
    exact ih

end Counter
