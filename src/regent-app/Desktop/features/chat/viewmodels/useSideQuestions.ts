import { useRef, useState } from 'react';
import { answerAside, sideQuestion } from '@/features/chat/data/sideQuestion';
import { type WorkContext, workCommand } from '@/features/chat/data/workCommands';
import { forgetLocalPreview } from '@/shared/state/localPreviews';
import type { ChatSession } from './useChatSession';

type Aside = { id: number; question: string; answer?: string };

export function useSideQuestions(open: ChatSession['ensureSession']) {
  const next = useRef(0);
  const [asides, set] = useState<Aside[]>([]);
  const dismiss = (id: number) => set((items) => items.filter((a) => a.id !== id));
  function handle(text: string, attachments: readonly File[] | undefined, context: WorkContext) {
    const work = workCommand(text, attachments?.length ?? 0, context);
    if (work !== undefined) {
      for (const file of attachments ?? []) forgetLocalPreview(file.name);
      void work.then((answer) => answer !== '' && note(answer));
      return true;
    }
    const question = sideQuestion(text);
    if (question === undefined) return false;
    const id = ++next.current;
    if (attachments?.length) {
      for (const file of attachments) forgetLocalPreview(file.name);
      set((items) => [...items, { id, question, answer: 'Side questions accept text only. No files were sent.' }]);
      return true;
    }
    set((items) => [...items, { id, question }]);
    void answerAside(question, open).then((answer) => {
      set((items) => items.map((a) => a.id === id ? { ...a, answer } : a));
    });
    return true;
  }
  const note = (answer: string) => {
    const id = ++next.current;
    set((items) => [...items, { id, question: '', answer }]);
  };
  return { handle, asides, dismiss, note };
}
