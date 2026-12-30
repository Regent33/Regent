// Set around a Markdown file that somebody looks at, as against a chat message:
// its pictures lie beside it in `folder` (`notes/`), and it loads nothing from
// the internet by itself.
import { createContext } from 'react';

export const MarkdownFile = createContext<{ readonly folder: string } | undefined>(undefined);
