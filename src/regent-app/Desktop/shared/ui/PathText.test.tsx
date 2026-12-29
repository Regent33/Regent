import { expect, test } from 'bun:test';
import type { ReactElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { PathLinkView, PathText } from '@/shared/ui/PathText';

const hit = { path: 'C:\\w\\out\\a.pdf', dir: false, opens: true };

interface Handlers {
  onClick: (e: object) => void;
  onKeyDown: (e: object) => void;
  onMouseDown: (e: object) => void;
}

function view(over: { opens?: boolean; armed?: boolean; mac?: boolean; beside?: boolean } = {}) {
  const calls = { activated: 0, beside: 0 };
  const element = PathLinkView({
    path: hit.path,
    hit: { ...hit, opens: over.opens ?? true },
    armed: over.armed ?? false,
    onHover: () => {},
    onActivate: () => {
      calls.activated += 1;
    },
    onBeside: over.beside === true ? () => (calls.beside += 1) : undefined,
    mac: over.mac ?? false,
  }) as ReactElement<Handlers & { title: string; className: string }>;
  return { calls, element, props: element.props };
}

function event(keys: { ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean; key?: string } = {}) {
  const seen = { prevented: false, stopped: false };
  return {
    seen,
    e: {
      ctrlKey: false,
      metaKey: false,
      altKey: false,
      key: 'x',
      ...keys,
      preventDefault: () => {
        seen.prevented = true;
      },
      stopPropagation: () => {
        seen.stopped = true;
      },
    },
  };
}

test('Ctrl+click opens; a plain click is left alone to select text', () => {
  const { calls, props } = view();
  const plain = event();
  props.onClick(plain.e);
  props.onMouseDown(plain.e);
  expect(calls.activated).toBe(0);
  expect(plain.seen.prevented).toBe(false);

  const ctrl = event({ ctrlKey: true });
  props.onClick(ctrl.e);
  expect(calls.activated).toBe(1);
  expect(ctrl.seen).toEqual({ prevented: true, stopped: true });
});

test('Cmd+click on macOS, where Ctrl+click is a right click', () => {
  const { calls, props } = view({ mac: true });
  props.onClick(event({ ctrlKey: true }).e);
  expect(calls.activated).toBe(0);
  props.onClick(event({ metaKey: true }).e);
  expect(calls.activated).toBe(1);
});

test('keyboard parity: Ctrl+Enter on a focused link opens, Enter alone does not', () => {
  const { calls, props } = view();
  props.onKeyDown(event({ key: 'Enter' }).e);
  expect(calls.activated).toBe(0);
  props.onKeyDown(event({ key: 'Enter', ctrlKey: true }).e);
  expect(calls.activated).toBe(1);
});

test('the tooltip names the gesture, and says when it only reveals', () => {
  expect(view().props.title).toBe('Ctrl+click to open');
  expect(view({ opens: false }).props.title).toBe('Ctrl+click to show in its folder');
  expect(view({ mac: true }).props.title).toBe('Cmd+click to open');
});

test('the affordance shows only while hovered with the modifier held', () => {
  expect(view({ armed: true }).props.className).toContain('cursor-pointer');
  expect(view({ armed: false }).props.className).not.toContain('cursor-pointer');
  const html = renderToStaticMarkup(view().element);
  expect(html).toContain('role="link"');
  expect(html).toContain('tabindex="0"');
});

test('before the shell confirms a path exists, it is plain text', () => {
  const html = renderToStaticMarkup(<PathText text="Saved to C:\w\out\a.pdf." />);
  expect(html).toBe('Saved to C:\\w\\out\\a.pdf.');
});

test('Alt+click or Alt+Enter opens a workspace file beside the chat, and nothing else does', () => {
  const { calls, props } = view({ beside: true });
  const alt = event({ altKey: true });
  props.onClick(alt.e);
  expect(alt.seen).toEqual({ prevented: true, stopped: true });
  props.onKeyDown(event({ key: 'Enter', altKey: true }).e);
  expect(calls).toEqual({ activated: 0, beside: 2 });
  props.onClick(event().e);
  props.onKeyDown(event({ key: 'Enter' }).e);
  props.onClick(event({ altKey: true, ctrlKey: true }).e);
  expect(calls).toEqual({ activated: 1, beside: 2 });
  expect(props.title).toBe('Ctrl+click to open. Alt+click to open beside the chat');
  expect(view({ beside: true, mac: true }).props.title).toContain('Option+click to open beside the chat');
});

test('a path the panel cannot reach leaves Alt+click alone', () => {
  const { calls, props } = view();
  const alt = event({ altKey: true });
  props.onClick(alt.e);
  expect(alt.seen.prevented).toBe(false);
  expect(calls).toEqual({ activated: 0, beside: 0 });
  expect(props.title).toBe('Ctrl+click to open');
});
