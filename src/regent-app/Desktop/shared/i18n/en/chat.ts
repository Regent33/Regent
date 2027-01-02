import { toolNames } from './toolNames';

export const chat = {
  chat: {
    composer: {
      placeholder: 'Send follow-up',
      placeholderNew: 'Ask anything',
      attach: 'Attach',
      attachRemove: (name: string): string => `Remove ${name}`,
      attachNoPreview: 'No preview',
      attachTooBig: 'File exceeds the 20 MB limit',
      /** A pasted or dropped folder (features/chat/data/folderBundle). */
      folderPartial: (name: string, files: number): string =>
        `Attached ${files} files from ${name}. Some exceeded the 200-file or 10 MB limit. For the whole folder, use Files, Open folder.`,
      folderUnreadable: (name: string, files: number): string =>
        `${files} ${files === 1 ? 'item' : 'items'} in ${name} couldn't be read and stayed out.`,
      folderEmpty: (name: string): string => `${name} has no files Regent can read.`,
      unreadable: (name: string): string =>
        `Couldn't read ${name}. For a folder, use Files, Open folder.`,
      attaching: 'Attaching files…',
      dropHint: 'Drop to attach',
      mic: 'Voice input',
      micStarting: 'Starting voice input',
      micStop: 'Stop and transcribe',
      micTranscribing: 'Transcribing voice input',
      micError: 'Voice input error',
      micProblems: {
        noAudio: 'No microphone audio was recorded.',
        unavailable: 'Voice input is not available in this webview.',
        failed: 'Microphone recording failed.',
        transcribe: (status: number): string => `Speech transcription failed (${status})`,
        decode: 'Audio decoding is not available in this webview.',
      },
      send: 'Send',
      stop: 'Stop',
      // Shown where "core: interrupted" would sit in red — but ONLY when the
      // interruption was a barge-in (you typed over the answer). Pressing Stop
      // still reports the backend's reason; you asked for nothing to follow, so
      // an acknowledgement of a message you never sent would be a lie.
      // Rotated rather than fixed, so a conversation with several barge-ins
      // doesn't repeat one line back at you.
      stopped: 'Stopped.',
      interrupted: [
        'Took note, picking up your new message.',
        'Understood, switching to what you just said.',
        'Noted. Moving to your new message.',
        'Got it, dropping that and taking this instead.',
        'Right, following your new direction.',
      ],
      auto: 'Auto',
      autoOn: 'Auto mode is on: Regent doesn’t ask before he acts',
      model: 'Model',
      openModelPicker: 'Choose a model',
      searchModels: 'Search models…',
      noModels: 'No matching models',
      fallbackActive: 'Main model unavailable. Answering on',
      slashCommands: 'Commands',
      closeCommands: 'Close commands',
      scrollToBottom: 'Scroll to bottom',
      contextOnHint: 'Regent can see this. Click to stop sharing it',
      contextOffHint: 'Not shared. Click to let Regent see it again',
      contextSelection: 'selection',
      contextClear: 'Forget this file',
    },
    /** Beside a step that handed work to agents. */
    agents: (n: number): string => (n === 1 ? '1 agent' : `${n} agents`),
    waiting: {
      title: (n: number): string => (n === 1 ? '1 message waits' : `${n} messages wait`),
      takeBack: 'Take it back into the box',
      enter: 'Enter now',
      interrupt: 'Interrupts',
      queue: 'Waits its turn',
      other: 'the other one',
    },
    /** Answers to /btw and short notes, above the message box. */
    aside: {
      dismiss: 'Close this note',
      usage: 'Use /btw followed by your side question.',
      tooLong: 'Keep a side question under 2,001 characters.',
      none: 'No side answer returned.',
    },
    find: {
      label: 'Find in this chat',
      position: (at: number, of: number): string => `${at} of ${of}`,
      none: 'No matches',
      previous: 'Previous match (Shift+Enter)',
      next: 'Next match (Enter)',
      close: 'Close (Esc)',
    },
    keep: { title: 'Should Regent remember this?', why: "He had just read something you didn't write, so he asks first.", yes: 'Remember', no: "Don't" },
    /** The buttons under a message. */
    turn: {
      copy: 'Copy',
      edit: 'Edit',
      again: 'Try again',
      send: 'Send',
      cancel: 'Cancel',
      replaces: 'This replaces everything after it.',
      cantGoBack: "This message can't be changed any more. Send it again as a new one.",
      noAnswer: 'This message got no answer.',
      brokeOff: 'The answer broke off here.',
    },
    toolNames,
    transcript: {
      thinking: 'Thinking',
      thoughtFor: (time: string): string => `Thought for ${time}`,
      codePlanning: 'Code task: planning (only reading)',
      codeExecuting: 'Code task: carrying out the plan',
      codeChecking: 'Code task: someone who didn’t write it tries it out',
      verifyPassed: 'Verify passed',
      verifyFailed: 'Verify failed',
      codeReverted: 'Changes reverted to the pre-task snapshot',
      time: (seconds: number): string =>
        seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`,
      backendGone: 'Regent’s engine stopped.',
      // States other than "finished" are reported as themselves — a job that
      // timed out or was cancelled must never read as done.
      jobFinished: (label: string, state: string): string =>
        state === 'finished'
          ? `Background job finished: ${label}. Send a message for the details`
          : `Background job ${state.replace('_', ' ')}: ${label}`,
      approvalTitle: 'Approval needed',
      showLines: (n: number): string => (n === 1 ? 'Show the whole line' : `Show all ${n} lines`),
      showLess: 'Show less',
      steps: (n: number): string => `${n} steps`,
      stepsFailed: (n: number): string => (n === 1 ? '1 failed' : `${n} failed`),
      moreFiles: (n: number): string => `+ ${n} more`,
      approve: 'Approve',
      deny: 'Deny',
      approved: 'Approved',
      denied: 'Denied',
      lapsed: 'Nobody answered in time, so it wasn’t done.',
    },
    question: {
      // Header chip. One request carries every question, so the count is known
      // up front and the card can say how much it is about to ask for.
      title: (n: number): string => (n === 1 ? 'Regent has a question' : `Regent has ${n} questions`),
      step: (at: number, of: number): string => `${at} of ${of}`,
      // Rank/multi-select need a legend; a single-select list does not.
      hintMulti: 'Pick as many as apply',
      hintRank: 'Pick in order of preference',
      confirmYes: 'Yes',
      confirmNo: 'No',
      custom: 'Something else…',
      customPlaceholder: 'Type your answer…',
      customSubmit: 'Send',
      customHint: 'Enter to send · Shift+Enter for a new line',
      skip: 'Skip',
      submit: 'Submit',
      dismiss: 'Dismiss these questions',
      dismissed: 'Dismissed',
      answerLine: (prompt: string, answer: string): string => `${prompt} → ${answer}`,
      // Screen-reader label for the option list itself.
      optionsLabel: 'Answer options',
    },
    markdown: {
      copyCode: 'Copy code',
      run: 'Run',
      runAgain: 'Run again',
      runClose: 'Close the terminal',
      copied: 'Copied',
      expand: 'Expand',
      collapse: 'Collapse',
      openImage: 'Open image',
      imageLoading: 'Loading image',
      imageFailed: 'This image could not be loaded.',
      pictureElsewhere: (site: string) => `Picture on ${site}. Open in browser`,
      closeImage: 'Close image',
      openDiagram: 'Open diagram full screen',
      closeDiagram: 'Close diagram',
      resetView: 'Reset view',
      turnDiagram: (words: string): string => `${words}. Drag it, or use the arrow keys, to turn it.`,
      embedLoad: 'Load',
      embedOpenExternal: 'Open externally',
      diagramError: 'Could not render diagram',
    },
  },
} as const;
