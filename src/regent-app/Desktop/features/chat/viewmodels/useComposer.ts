import { afterEffortSave } from '@/shared/ui/effort/settings';
import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
} from 'react';
import { t } from '@/shared/i18n/t';
import { useTurnActivity } from '@/shared/state/deaconBus';
import { turnBegan } from '@/shared/state/turnActivity';
import { draftOf, keepDraft, NEW_CHAT } from '../data/drafts';
import { useComposerAttachments } from './useComposerAttachments';
import { useInputHistory } from './useInputHistory';
import { useSlashMenu } from './useSlashMenu';
import { useElapsedSeconds } from './useElapsedSeconds';
import { useSpeechToText } from './useSpeechToText';
import type { useWaiting } from './useWaiting';
export interface ComposerProps {
  busy: boolean;
  sessionId: string | undefined;
  /** `otherWay` (Ctrl or Cmd): while he works, not what the setting says but
   * the other one, interrupting or waiting. */
  onSubmit: (text: string, attachments?: readonly File[], otherWay?: boolean) => void;
  onStop: () => void;
  placeholder?: string;
  initialValue?: string;
  clearOnSubmit?: boolean;
  /** Messages that wait for him to be done. */
  waiting?: Pick<ReturnType<typeof useWaiting>, 'items' | 'takeBack' | 'putBack'>;
  /** Nothing said yet in this chat: Regent's shades stand on the box. */
  fresh?: boolean;
}

function formatElapsed(totalSeconds: number): string {
  if (totalSeconds < 60) return `${totalSeconds}s`;
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function useComposer({
  sessionId,
  onSubmit,
  placeholder,
  initialValue,
  clearOnSubmit = true,
  fresh = false,
  waiting,
}: ComposerProps) {
  const s = t().chat.composer;
  const inputPlaceholder = placeholder ?? (fresh ? s.placeholderNew : s.placeholder);
  const chat = sessionId ?? NEW_CHAT;
  const [value, setValue] = useState(() => draftOf(chat).text);
  const [expanded, setExpanded] = useState(false);
  const clusterInnerRef = useRef<HTMLDivElement>(null);
  const [clusterWidth, setClusterWidth] = useState<number>();
  const attachments = useComposerAttachments(() => draftOf(chat).files);
  const { files, setFiles } = attachments;
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const valueRef = useRef(value);
  const speechBaseRef = useRef<string | undefined>(undefined);
  const history = useInputHistory();

  const setText = useCallback((next: string) => {
    valueRef.current = next;
    setValue(next);
  }, []);

  useEffect(() => {
    valueRef.current = value;
  }, [value]);

  const written = useRef(chat);
  useEffect(() => {
    // A new chat got its name: what stands in the box goes along.
    if (written.current !== chat) keepDraft(written.current, { text: '', files: [] });
    written.current = chat;
    keepDraft(chat, { text: value, files });
  }, [chat, value, files]);

  // Ready to type in. Not from under a pop-up.
  useEffect(() => {
    const box = textareaRef.current;
    if (box === null || document.querySelector('[role="dialog"]') !== null) return;
    box.focus({ preventScroll: true });
    box.setSelectionRange(box.value.length, box.value.length);
  }, []);

  useEffect(() => {
    if (initialValue === undefined) return;
    setText(initialValue);
    textareaRef.current?.focus(); // words were begun for you: go on from their end
  }, [initialValue, setText]);

  // Messages that were waiting come back before what stands here.
  const putBack = waiting?.putBack;
  useEffect(() => {
    if (putBack === undefined) return;
    setText([putBack.text, valueRef.current].filter((text) => text !== '').join('\n\n'));
    setFiles((now) => [...putBack.files, ...now]);
    textareaRef.current?.focus();
  }, [putBack, setText, setFiles]);

  const mergeSpeechText = useCallback((base: string, spoken: string) => {
    if (spoken.trim() === '') return base;
    return `${base}${base.trim() === '' || /\s$/.test(base) ? '' : ' '}${spoken}`;
  }, []);

  const speechCallbacks = useMemo(
    () => ({
      onStart: () => {
        speechBaseRef.current = valueRef.current;
      },
      onPreview: (spoken: string) => {
        const base = speechBaseRef.current ?? valueRef.current;
        setText(mergeSpeechText(base, spoken));
      },
      onFinal: (spoken: string) => {
        const base = speechBaseRef.current ?? valueRef.current;
        speechBaseRef.current = undefined;
        setText(mergeSpeechText(base, spoken));
        textareaRef.current?.focus();
      },
      onCancel: () => {
        if (speechBaseRef.current !== undefined) setText(speechBaseRef.current);
        speechBaseRef.current = undefined;
      },
    }),
    [mergeSpeechText, setText],
  );

  const speech = useSpeechToText(speechCallbacks);
  const slash = useSlashMenu(value, setText, () => textareaRef.current?.focus(), sessionId);
  const collapsed = expanded && speech.state === 'idle';
  useLayoutEffect(() => {
    const el = clusterInnerRef.current;
    if (el === null) return;
    const measure = () => setClusterWidth(el.offsetWidth || undefined);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const elapsed = useElapsedSeconds(useTurnActivity(sessionId) === 'running', () => turnBegan(sessionId));
  const micLabel =
    speech.state === 'recording'
      ? s.micStop
      : speech.state === 'transcribing'
        ? s.micTranscribing
        : speech.state === 'starting'
          ? s.micStarting
          : s.mic;

  const submit = (otherWay = false) => {
    if (attachments.pending) return;
    const text = valueRef.current.trim();
    if (text === '' && files.length === 0) return;
    afterEffortSave(() => onSubmit(text, files.length > 0 ? files : undefined, otherWay));
    if (text !== '') history.record(text);
    if (clearOnSubmit) setText('');
    setFiles([]);
    slash.reset();
    textareaRef.current?.focus();
  };

  const onKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (slash.onKeyDown(e)) return;
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      submit(e.ctrlKey || e.metaKey);
      return;
    }
    if (e.key === 'ArrowUp') {
      const next = history.up(value);
      if (next !== undefined) {
        e.preventDefault();
        setText(next);
      }
      return;
    }
    if (e.key === 'ArrowDown') {
      const next = history.down(value);
      if (next !== undefined) {
        e.preventDefault();
        setText(next);
      }
    }
  };

  return {
    ...attachments,
    s,
    inputPlaceholder,
    value,
    setText,
    setExpanded,
    clusterInnerRef,
    clusterWidth,
    textareaRef,
    speech,
    slash,
    collapsed,
    elapsed: elapsed === undefined ? undefined : formatElapsed(elapsed),
    micLabel,
    submit,
    onKeyDown,
  };
}
