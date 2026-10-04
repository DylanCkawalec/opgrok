/-
  C-G1 — model of the dangling-edge check in `m2.graph.validate`.
  If `edgesClosed nodes edges = true` then every edge endpoint is in `nodes`.
  STATUS: stated, not machine-checked here (no Lean toolchain on the box).
-/
namespace SupergrokTracn

structure Edge where
  src : String
  dst : String

def edgesClosed (nodes : List String) (edges : List Edge) : Bool :=
  edges.all (fun e => nodes.contains e.src && nodes.contains e.dst)

theorem edgesClosed_sound (nodes : List String) (edges : List Edge)
    (h : edgesClosed nodes edges = true) :
    ∀ e ∈ edges, e.src ∈ nodes ∧ e.dst ∈ nodes := by
  intro e he
  unfold edgesClosed at h
  have h1 := (List.all_eq_true.mp h) e he
  -- `contains` is `elem`; `elem_eq_mem` turns it into `decide (_ ∈ _)`.
  simpa [List.contains, Bool.and_eq_true, List.elem_eq_mem] using h1

end SupergrokTracn
