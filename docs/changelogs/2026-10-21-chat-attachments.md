# Chat file drops and pasted images — 2026-10-21

## Changes

- Enabled native file drops for the main desktop window. Chat previously relied
  only on HTML drop events and silently did nothing when file contents were absent.
- Native files enter the same attachment.put flow as the paperclip picker, with
  no extension filter and the existing 20 MB limit.
- Native reads require a one-use, five-minute grant populated by the OS-drop
  callback. The grant holds the selected file handle. Other windows, unselected
  paths, expired/replayed grants, folders, and oversized files are rejected.
  Reading is bounded even if a selected file grows after the drop.
- Added clipboard-file handling to the composer. Screenshots receive unique
  names so repeated pastes cannot overwrite each other during staging. Plain
  text and image captions retain their normal paste behavior.
- Oversized clipboard images reach size validation without first copying bytes.
- Native and browser drop routes are mutually exclusive to prevent duplicates;
  browser file navigation remains suppressed. Cleanup ignores completed reads
  after chat unmounts, and partial failures retain valid dropped files.
- Attachments can be prepared while a reply runs. Pending reads show a status
  and temporarily block Send/Enter; errors are announced in the composer.
- Split the oversized composer into viewmodel and presentation components,
  preserving speech, history, slash menus, context, and control behavior.

## Verification

- Desktop suite: 553 passed, 0 failed, across 81 files.
- Native file-reader unit suite: 5 passed, 0 failed, compiled with rustc --test.
- TypeScript: passed.
- Vite production build: passed; existing large-chunk warning remains.
- Rust desktop: cargo check --offline --locked --release passed.
- git diff --check: passed. Largest changed/new source file: 217 lines.
- No dependencies added; no general filesystem plugin access granted.

## Review and limits

- UI review: paperclip remains available, pending reads provide feedback, errors
  have an alert role, and the established layout and controls are retained.
- Security review: native callbacks authorize file handles; JS events cannot
  authorize arbitrary paths. The reader is limited to the main window and
  selected regular files. File bytes are never executed by this path.
- The review was scoped and static, with local unit checks; no live security
  probes, external API calls, or owner-app CDP interaction were performed.
- Native Explorer drops and the actual OS clipboard need a manual smoke check
  in the rebuilt app. A native installer was not rebuilt or installed here.
- This fixes attachment intake; it does not promise model decoding of every
  possible format. The backend retains its existing file-reading behavior.

## Apply locally

Rebuild the desktop NSIS bundle, close Regent, then run that installer. This
change does not modify the deacon, gateway, or voice-server binaries.
Test a PDF, image, archive, extensionless file, repeated screenshot pastes,
normal text paste, and an oversized file. Confirm attachment chips appear
before sending. Keep Regent and Explorer at the same Windows privilege level.
