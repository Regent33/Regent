import { parseSlashCommand } from './localCommands';
import { settleLocalPreviews } from '@/shared/state/localPreviews';

interface Controls {
  busy: boolean;
  pending: boolean;
  fresh(): void;
  stop(): void;
  respond(approved: boolean): void;
  note(message: string): void;
}

// Handle in the same event as the button press, before barge-in or queueing.
// In particular, an approval must never be delivered to a later turn.
export function handleChatControl(text: string, files: readonly File[], controls: Controls): boolean {
  const cmd = parseSlashCommand(text);
  if (!cmd || !['stop', 'new', 'clear', 'approve', 'deny'].includes(cmd.name)) return false;
  if (cmd.args || files.length) {
    settleLocalPreviews(files.map(file => file.name));
    controls.note('Send /' + cmd.name + ' on its own, without files or extra text.');
  } else if (cmd.name === 'stop') {
    if (controls.busy) controls.stop();
    else controls.note('No turn is running.');
  } else if (cmd.name === 'approve' || cmd.name === 'deny') {
    if (controls.pending) controls.respond(cmd.name === 'approve');
    else controls.note('No action is awaiting approval.');
  } else if (controls.busy) {
    controls.note('Use /stop before starting a new conversation.');
  } else controls.fresh();
  return true;
}
