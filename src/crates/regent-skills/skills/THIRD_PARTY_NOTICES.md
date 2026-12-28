# Third-party notices

Skills bundled with Regent that are other people's work. Each section names the
skill, where it came from, which version was vetted, and its licence. The full
licence texts are at the end. All of them are MIT.

Regent adapts the text where it must (tool names, platform paths, descriptions)
and says so in the skill; the method text is the upstream's.

Every copyright line below is the one published in the upstream repository's
LICENSE file (read through the GitHub API on 2026-11-02).

## obra/superpowers

Source: https://github.com/obra/superpowers (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Version: 7.0.0, installed copy vetted 2026-10-23
Licence: MIT, Copyright (c) 2025 Jesse Vincent (text below)

Left out: `diagnosing-superpowers`. It analyses Claude Code session logs and the
Claude Code plugin install, so it has no meaning in Regent. The visual
companion of `brainstorming` (a local browser server) and the skill-authoring
test transcripts of `systematic-debugging` and `writing-skills` are not bundled.

### using-superpowers

Source: https://github.com/obra/superpowers/tree/main/skills/using-superpowers
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent
Starts every task by checking for a skill.

### brainstorming

Source: https://github.com/obra/superpowers/tree/main/skills/brainstorming
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### writing-plans

Source: https://github.com/obra/superpowers/tree/main/skills/writing-plans
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### executing-plans

Source: https://github.com/obra/superpowers/tree/main/skills/executing-plans
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### subagent-driven-development

Source: https://github.com/obra/superpowers/tree/main/skills/subagent-driven-development
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### dispatching-parallel-agents

Source: https://github.com/obra/superpowers/tree/main/skills/dispatching-parallel-agents
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### requesting-code-review

Source: https://github.com/obra/superpowers/tree/main/skills/requesting-code-review
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### receiving-code-review

Source: https://github.com/obra/superpowers/tree/main/skills/receiving-code-review
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### verification-before-completion

Source: https://github.com/obra/superpowers/tree/main/skills/verification-before-completion
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### finishing-a-development-branch

Source: https://github.com/obra/superpowers/tree/main/skills/finishing-a-development-branch
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### using-git-worktrees

Source: https://github.com/obra/superpowers/tree/main/skills/using-git-worktrees
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### writing-skills

Source: https://github.com/obra/superpowers/tree/main/skills/writing-skills
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent

### systematic-debugging

Source: https://github.com/obra/superpowers/tree/main/skills/systematic-debugging
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent
Replaces the earlier Hermes port of the same name.

### test-driven-development

Source: https://github.com/obra/superpowers/tree/main/skills/test-driven-development
Version: 7.0.0 (commit bb92a77741419a4ab5f06e711a283343f1ada0c3)
Licence: MIT, Copyright (c) 2025 Jesse Vincent
Replaces the earlier Hermes port of the same name.

## Other skills

### ponytail

Source: https://github.com/DietrichGebert/ponytail (commit 16f29800fd2681bdf24f3eb4ccffe38be3baec6b)
Version: 4.8.4, installed copy vetted 2026-10-23
Licence: MIT, Copyright (c) 2026 DietrichGebert (text below)

### code-reviewer

Source: https://github.com/Jeffallan/claude-skills (skill `code-reviewer`)
Version: upstream copy as installed (metadata version 1.1.0), vetted 2026-11-03
Changes: frontmatter rewritten to Regent's bundled format (60-character description,
upstream `allowed-tools: Read, Grep, Glob` stated as a one-line note naming Regent's
`read_file`, `search_files` and `glob`); the "Reference Guide" table is omitted because the
six reference files it names are not part of the installed copy. Everything else is verbatim.
Licence: MIT, the upstream skill's own `license: MIT` field (text below)

### security-audit

Origin: https://github.com/cloudflare/security-audit-skill, Cloudflare's own skill
Copied from: https://github.com/sickn33/agentic-awesome-skills (skill `cloudflare-security-audit`)
Version: installed copy vetted 2026-10-23 (added to the aggregator 2026-07-13); content
unchanged, only renamed from `cloudflare-security-audit`. The rename keeps Regent from implying
Cloudflare endorses it, and the origin is credited here.
Licence: MIT, Copyright (c) 2025-2026 Cloudflare, Inc. (text below); the aggregator's own MIT
licence is reproduced too

### design-taste-frontend

Source: https://github.com/Leonxlnx/taste-skill (skills/taste-skill, folder hash
a6d128e53b4ec0238baee751dde33bf707adb5ec)
Version: installed copy of 2026-09-19, vetted 2026-10-23
Licence: MIT (text below)

### reverse-engineer-anything

Source: https://github.com/morluto/rea (npm package `rea-agents`); the skill is the one
the REA setup installs, metadata version 49
Version: skill v49, vetted 2026-10-23; adapted so REA runs through its `rea` CLI
with the `terminal` tool (no MCP registration, no `npx`)
Licence: MIT (text below)

## Earlier ports

Skills that shipped before the ones above. Each says in its own text that it
is adapted; their licence texts are at the end.

### Hermes Agent: humanizer, spike, sketch, github-pr-workflow, arxiv, maps

Source: https://github.com/NousResearch/hermes-agent (the skills of the same names)
Version: ported 2026-07-16 (ADR-037), rewritten for Regent's tools
Licence: MIT, Copyright (c) 2025 Nous Research (text below)

`humanizer` also draws on Wikipedia's "Signs of AI Writing" guide
(WikiProject AI Cleanup).

### career-ops

Source: https://github.com/santifer/career-ops
Version: methodology distilled for Regent's built-in tools, 2026-07
Licence: MIT, Copyright (c) 2026 Santiago Fernández de Valderrama (text below)

### secure-code-guardian

Regent's own text, written for its security-review step and tied to Regent's
sandbox and jail rules. It shares a name with a skill in
https://github.com/Jeffallan/claude-skills but does not copy it; that
repository's licence is included below for `code-reviewer`.

## Licence texts

#### MIT License, obra/superpowers

MIT License

Copyright (c) 2025 Jesse Vincent

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, DietrichGebert/ponytail

MIT License

Copyright (c) 2026 DietrichGebert

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, Jeffallan/claude-skills

MIT License

Copyright (c) 2025

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, cloudflare/security-audit-skill

Origin of `security-audit`.

MIT License

Copyright (c) 2025-2026 Cloudflare, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, sickn33/agentic-awesome-skills

MIT License

Copyright (c) 2026 Antigravity User

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, Leonxlnx/taste-skill

MIT License

Copyright (c) 2026 Leonxlnx

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, morluto/rea

MIT License

Copyright (c) 2026 morluto

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, NousResearch/hermes-agent

MIT License

Copyright (c) 2025 Nous Research

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

#### MIT License, santifer/career-ops

MIT License

Copyright (c) 2026 Santiago Fernández de Valderrama

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
