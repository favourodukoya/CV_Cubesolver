// jsdom has no WebGL. Report "unsupported" quietly instead of logging an error per test.
if (typeof HTMLCanvasElement !== 'undefined') {
  HTMLCanvasElement.prototype.getContext = (() => null) as never
}

// jsdom cannot play video either.
if (typeof HTMLMediaElement !== 'undefined') {
  HTMLMediaElement.prototype.play = async () => {}
}
