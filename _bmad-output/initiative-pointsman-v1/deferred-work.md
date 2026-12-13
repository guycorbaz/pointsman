- source_plan: `_bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-a-document-seen-twice-waits-for-a-person-plan.md`
  summary: A source that is gone while its document still waits for its deletion stays pending, so the same file coming back later is deleted without `document.source_reappeared`, whatever `reappear_days` says.
  evidence: `source_deleted_at` is written after the deletion; a stop in between, or a person who removes a kept file, leaves it empty, and nothing looks at it again. No document is lost.
