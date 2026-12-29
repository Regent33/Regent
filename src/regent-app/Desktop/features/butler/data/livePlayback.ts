import type { AnswerStarted } from './responseTime';
import { type Playing, resumePlayback } from './speechClient';

// Voice providers can send dozens of short packets a second. Schedule each
// decoded chunk on the same audio clock while earlier audio is still playing.
export class LivePlayback {
  private next = 0;
  private readonly sources = new Set<AudioBufferSourceNode>();
  private finish?: () => void;

  constructor(
    private readonly ctx: AudioContext,
    private readonly out: AudioNode,
    private readonly playing: Playing,
    private readonly signal: AbortSignal,
  ) {
    signal.addEventListener('abort', this.stop, { once: true });
  }

  async queue(wav: string, mark?: AnswerStarted): Promise<void> {
    if (this.signal.aborted) return;
    const bytes = Uint8Array.from(atob(wav), c => c.charCodeAt(0));
    const audio = await this.ctx.decodeAudioData(bytes.buffer);
    if (this.ctx.state === 'suspended' && !(await resumePlayback(this.ctx))) throw Error('Audio suspended');
    if (this.signal.aborted) return;
    const node = this.ctx.createBufferSource();
    node.buffer = audio;
    node.connect(this.out);
    node.onended = () => this.remove(node);
    const at = Math.max(this.ctx.currentTime, this.next);
    node.start(at);
    mark?.(audio, this.ctx, at);
    this.next = at + audio.duration;
    this.sources.add(node);
    this.playing.src = node;
  }

  private remove(node: AudioBufferSourceNode) {
    if (!this.sources.delete(node)) return;
    node.onended = null;
    node.disconnect();
    if (this.playing.src === node) this.playing.src = null;
    if (!this.sources.size) this.finish?.();
  }

  private stop = () => {
    for (const node of this.sources) {
      try { node.stop(); } catch { /* device already closed */ }
      this.remove(node);
    }
  };

  async drain(): Promise<void> {
    if (this.sources.size) {
      await new Promise<void>(resolve => {
        const timer = setTimeout(this.stop, Math.max(0, this.next - this.ctx.currentTime) * 1000 + 750);
        this.finish = () => { clearTimeout(timer); resolve(); };
      });
    }
    this.signal.removeEventListener('abort', this.stop);
  }
}
