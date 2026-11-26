---
type: llm
focus: trace
weight: 1
---

review.md flags that the search field wrapper uses Size::fill() followed by the "New folder" button in the same horizontal row, so the button is pushed out, and fixes it with .content(Content::flex()) on the row and Size::flex(1.) on the field (or an equivalent Freya fix that keeps the button inside)
