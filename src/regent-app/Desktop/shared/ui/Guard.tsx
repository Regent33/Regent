// One page that fails must not leave an empty window. It says so in its own
// place, the rest goes on, and it can be loaded again.
import { Component, type ReactNode } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';

interface State {
  readonly failed?: boolean;
}

export class Guard extends Component<{ readonly children: ReactNode }, State> {
  override state: State = {};

  static getDerivedStateFromError(): State {
    return { failed: true };
  }

  override componentDidCatch(error: unknown): void {
    // As if nobody had caught it, so it gets into the engine's log.
    reportError(error);
  }

  override render(): ReactNode {
    if (this.state.failed !== true) return this.props.children;
    const s = t().ui;
    return (
      <div className="grid h-full min-h-60 place-content-center justify-items-center gap-2 text-text-primary">
        <ErrorState title={s.stopped} description={s.stoppedAbout} />
        <Button size="sm" onClick={() => this.setState({ failed: false })}>
          {s.loadAgain}
        </Button>
      </div>
    );
  }
}
