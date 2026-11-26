---
type: llm
focus: trace
weight: 1
---

review.md flags that long file names in the row have no truncation and proposes .max_lines(1) with .text_overflow(TextOverflow::Ellipsis) inside the flex child
