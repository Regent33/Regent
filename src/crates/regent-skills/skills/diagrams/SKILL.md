---
name: diagrams
description: "The fields of every diagram the Regent App draws."
version: 1.0.0
created_by: bundled
pinned: true
tags: [diagrams, charts, maths, physics, chemistry, biology, programming]
---

# Diagrams in an answer

Put one fenced `json` block where the picture belongs in your reply. The App draws it there and
the person never sees the JSON. Do not save it to a file and do not use a tool for it. Only where
your instructions say that diagrams are drawn: a terminal or Telegram would show the JSON.

```json
{"type": "flow", "title": "Photosynthesis", "nodes": [{"id": "a", "label": "Sunlight"}, {"id": "b", "label": "Leaf"}], "edges": [{"from": "a", "to": "b"}]}
```

- `type` is a name from the list below, `title` is a short text, and the fields follow.
- Strict JSON: every key in quotes, no comments, no trailing comma.
- Pick the kind made for the subject before a plain flow or mindmap.
- Keep it small, about ten items, with labels of a few words.
- What is drawn is true: numbers match their labels, and everything the text names is there.
- A person who names a kind gets that kind.

Each line reads `name {fields} what for`. `?` may be left out, `[..]` is a list, `n` a number,
`a|b` one of them, and any other word is a short text.

