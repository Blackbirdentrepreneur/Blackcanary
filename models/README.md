# Models

No model is approved for distribution yet (spec rule 9). Weights are never
committed to git (`.gitignore` blocks common weight formats).

`manifests/` will hold signed manifests in the schema defined by
`crates/bc-model-manifest`. A manifest records model id, version, SHA-256,
sample rate, frame size, lookahead, tensor shapes, runtime, **separate code
and weights licences**, training-data provenance, and whether commercial use
has been approved after legal review.

See `model-lab/` for candidate evaluation and
`docs/MODEL_EVALUATION.md` for the selection gate.
