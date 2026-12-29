// Runs before any script of a page, in its frames too: a page Regent draws has
// nobody to call. No content policy covers WebRTC, and it goes past any proxy.
for (const name of [
  'RTCPeerConnection',
  'webkitRTCPeerConnection',
  'RTCDataChannel',
  'WebTransport',
]) {
  delete globalThis[name];
}
