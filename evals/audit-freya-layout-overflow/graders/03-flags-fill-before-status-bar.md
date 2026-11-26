---
type: llm
focus: trace
weight: 1
---

review.md flags that the panes row uses height Size::fill() and is followed by the status bar, which ends up outside the window, and fixes it with a Content::flex() column and Size::flex(1.) on the panes row
