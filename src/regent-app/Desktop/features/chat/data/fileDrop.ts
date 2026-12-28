export type NativeDrop = { type: 'enter' | 'over' | 'leave' } | { type: 'drop'; paths: string[] };
export type DropTarget = Pick<Window, 'addEventListener' | 'removeEventListener'>;
interface Callbacks {
  enabled(): boolean;
  onFiles(files: readonly File[]): void;
  onError(error: string): void;
  onDragging(dragging: boolean): void;
  onReading?(reading: boolean): void;
}
interface NativeFiles {
  listen(handler: (event: NativeDrop) => void): Promise<() => void>;
  read(path: string): Promise<File>;
}

export function watchFileDrop(target: DropTarget, callbacks: Callbacks, native?: NativeFiles): () => void {
  let closed = false;
  let depth = 0;
  let pending = 0;
  let unlisten: (() => void) | undefined;
  const active = () => !closed && callbacks.enabled();
  const fileTransfer = (event: Event) => {
    const e = event as DragEvent;
    const transfer = e.dataTransfer;
    if (!transfer || !Array.from(transfer.types).includes('Files')) return null;
    e.preventDefault();
    return transfer;
  };
  const enter = (event: Event) => {
    if (!fileTransfer(event) || native) return;
    depth++;
    callbacks.onDragging(active());
  };
  const over = (event: Event) => {
    const transfer = fileTransfer(event);
    if (transfer) transfer.dropEffect = active() ? 'copy' : 'none';
  };
  const leave = (event: Event) => {
    if (!fileTransfer(event) || native) return;
    depth = Math.max(0, depth - 1);
    if (depth === 0) callbacks.onDragging(false);
  };
  const drop = (event: Event) => {
    const transfer = fileTransfer(event);
    if (!transfer) return;
    depth = 0;
    callbacks.onDragging(false);
    // Tauri and DOM events must never enqueue the same files twice.
    if (!native && active() && transfer.files.length > 0) {
      callbacks.onFiles(Array.from(transfer.files));
    }
  };
  const reset = () => {
    depth = 0;
    callbacks.onDragging(false);
  };
  const listeners = { dragenter: enter, dragover: over, dragleave: leave, drop, dragend: reset, blur: reset };
  for (const [name, handler] of Object.entries(listeners)) target.addEventListener(name, handler);

  const readDrop = async (paths: string[]) => {
    if (!native || !active()) return;
    pending++;
    callbacks.onReading?.(true);
    try {
      const files: File[] = [];
      const errors: string[] = [];
      for (const path of paths) {
        if (!active()) return;
        try {
          files.push(await native.read(path));
        } catch (error) {
          const name = path.split(/[\\/]/).pop() ?? path;
          errors.push(`${name}: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
      if (!active()) return;
      if (files.length > 0) callbacks.onFiles(files);
      // Adding valid files clears the previous error, so report failures last.
      if (errors.length > 0) callbacks.onError(errors.join('\n'));
    } finally {
      pending--;
      if (!closed) callbacks.onReading?.(pending > 0);
    }
  };
  if (native) {
    void native
      .listen((event) => {
        if (closed) return;
        callbacks.onDragging(active() && (event.type === 'enter' || event.type === 'over'));
        if (event.type === 'drop') void readDrop(event.paths);
      })
      .then((stop) => {
        if (closed) stop();
        else unlisten = stop;
      })
      .catch((error) => {
        if (!closed) callbacks.onError(`File drop unavailable: ${String(error)}`);
      });
  }
  return () => {
    closed = true;
    unlisten?.();
    for (const [name, handler] of Object.entries(listeners)) target.removeEventListener(name, handler);
  };
}
