'use client';
// What the update notice opens: the two versions, the download, and the second
// click that closes Regent and opens Setup.
import { type ReactNode, useEffect, useRef } from 'react';
import type { Step } from '@/features/shell/viewmodels/useAppUpdate';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';

export interface UpdateCardProps {
  readonly step: Step;
  readonly have: string;
  readonly latest: string;
  /** What closing stops, when background jobs run. */
  readonly jobs?: string;
  readonly onDownload: () => void;
  readonly onCancel: () => void;
  readonly onOpen: () => void;
  /** The release page: what's new, and the way out when something fails. */
  readonly onNotes: () => void;
  readonly onLater: () => void;
}

export function UpdateCard(props: UpdateCardProps) {
  const { step } = props;
  const title = useRef<HTMLHeadingElement>(null);

  // A step replaces the buttons, so the pressed one is gone: keyboard and
  // screen reader go on from the new title, not from the top of the page.
  const first = useRef(true);
  useEffect(() => {
    if (first.current) first.current = false;
    else if (document.activeElement === document.body) title.current?.focus();
  }, [step.at]);

  const { heading, body, actions } = content(props);
  return (
    <div className="space-y-2.5 p-3 text-xs text-text-secondary">
      <h2 ref={title} tabIndex={-1} className="text-sm font-semibold text-text-primary outline-none!">
        {heading}
      </h2>
      {body}
      <div className="flex flex-wrap justify-end gap-2 pt-1">{actions}</div>
    </div>
  );
}

function content(props: UpdateCardProps): { heading: string; body: ReactNode; actions: ReactNode } {
  const s = t().appUpdate;
  const { step, have, latest } = props;
  switch (step.at) {
    case 'offer':
      return {
        heading: s.title(latest),
        body: (
          <>
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-0.5 tabular-nums">
              <dt className="text-text-tertiary">{s.have}</dt>
              <dd className="text-text-primary">{have}</dd>
              <dt className="text-text-tertiary">{s.latest}</dt>
              <dd className="text-text-primary">{latest}</dd>
            </dl>
            <p>{s.about}</p>
          </>
        ),
        actions: (
          <>
            <Button variant="secondary" size="sm" onClick={props.onNotes}>
              {s.whatsNew}
            </Button>
            <Button size="sm" onClick={props.onDownload}>
              {s.download}
            </Button>
          </>
        ),
      };
    case 'downloading':
      return {
        heading: s.downloading,
        body: <Progress label={s.downloading} percent={step.percent} />,
        actions: (
          <Button variant="secondary" size="sm" onClick={props.onCancel}>
            {s.cancel}
          </Button>
        ),
      };
    case 'ready':
      return {
        heading: s.ready(step.version),
        body: (
          <>
            <p>{s.next}</p>
            {props.jobs !== undefined && <p className="text-text-primary">{props.jobs}</p>}
            <p>{s.terminal}</p>
          </>
        ),
        actions: (
          <>
            <Button variant="secondary" size="sm" onClick={props.onLater}>
              {s.later}
            </Button>
            <Button size="sm" onClick={props.onOpen}>
              {s.open}
            </Button>
          </>
        ),
      };
    case 'opening':
      return {
        heading: s.opening,
        body: <p>{s.next}</p>,
        actions: (
          <Button size="sm" disabled>
            {s.open}
          </Button>
        ),
      };
    case 'failed':
      return {
        heading: s.failed,
        body: <p role="alert">{s.problems[step.problem]}</p>,
        actions: (
          <>
            <Button variant="secondary" size="sm" onClick={props.onNotes}>
              {s.releasePage}
            </Button>
            <Button size="sm" onClick={props.onDownload}>
              {s.retry}
            </Button>
          </>
        ),
      };
  }
}

function Progress({ label, percent }: { label: string; percent: number }) {
  const known = percent > 0;
  return (
    <div className="flex items-center gap-3">
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={known ? percent : undefined}
        className="h-1 flex-1 overflow-hidden rounded-full bg-track"
      >
        {/* A pulse until the first number comes. */}
        <div
          className={`h-full rounded-full bg-accent motion-safe:transition-[width] motion-safe:duration-200 ${known ? '' : 'w-full opacity-40 motion-safe:animate-pulse'}`}
          style={known ? { width: `${percent}%` } : undefined}
        />
      </div>
      {known && (
        <span aria-hidden className="w-8 text-right tabular-nums text-text-primary">
          {`${percent}%`}
        </span>
      )}
    </div>
  );
}
