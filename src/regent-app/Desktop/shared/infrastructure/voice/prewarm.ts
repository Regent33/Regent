// Whether the speech models are loaded with the App. Off unless picked: they
// take about a gigabyte, and load while you start to talk. On this computer only.
const key = 'regent.voice.prewarm';

export function voicePrewarm(): boolean {
  try {
    return localStorage.getItem(key) === 'on';
  } catch {
    return false;
  }
}

export function setVoicePrewarm(on: boolean): boolean {
  try {
    localStorage.setItem(key, on ? 'on' : 'off');
  } catch {
    return false;
  }
  return true;
}
