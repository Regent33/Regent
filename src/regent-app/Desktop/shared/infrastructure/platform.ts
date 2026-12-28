// The one place the page reads which system it runs on: WebView2 on Windows
// serves the shell's own schemes (`regent-create`, `regent-artifact`) under a
// different address than the other platforms.
export function isWindows(): boolean {
  return typeof navigator !== 'undefined' && /windows/i.test(navigator.userAgent);
}
