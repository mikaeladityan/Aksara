# SSE — frontend

## BFF route

`src/routes/bff/<feature>/[id]/events/+server.ts` checks the operation, calls the API with
`event.request.signal`, and returns `new Response(upstream.body, ...)`.

- Headers: `content-type: text/event-stream`, `cache-control: no-store, no-transform`, `x-accel-buffering: no`.
- The signal ends the API stream when the browser leaves. Without it, dead streams pile up.
- Do not use the normal request timeout for this call. Do not read the body.
- An error of the API becomes a normal JSON error with its status. `EventSource` then stops retrying.

## Client

In `packages/web-core`. `read` invalidates the query keys of the screen.

```ts
const POLL_MS = 5_000;
const MAX_FAILURES = 3;

/** Opens the stream while the tab is visible. `read` runs after each event, each connect, and each poll. */
export function followLive(url: string, read: () => void): () => void {
    let source: EventSource | undefined;
    let timer: ReturnType<typeof setInterval> | undefined;
    let failures = 0;

    const stop = () => {
        source?.close();
        source = undefined;
        clearInterval(timer);
        timer = undefined;
    };
    const start = () => {
        if (document.hidden || source || timer) return;
        if (failures >= MAX_FAILURES) {
            timer = setInterval(read, POLL_MS);
            return;
        }
        source = new EventSource(url);
        source.onopen = () => {
            failures = 0;
            read();
        };
        source.onmessage = read;
        source.onerror = () => {
            failures += 1;
            // The browser retries by itself, except after a refused answer (readyState CLOSED).
            if (failures >= MAX_FAILURES || source?.readyState === EventSource.CLOSED) {
                failures = MAX_FAILURES;
                stop();
                start();
            }
        };
    };
    const onVisibility = () => {
        stop();
        if (!document.hidden) {
            failures = 0;
            start();
            read();
        }
    };
    document.addEventListener("visibilitychange", onVisibility);
    start();
    return () => {
        document.removeEventListener("visibilitychange", onVisibility);
        stop();
    };
}
```

- Call it in one `$effect` of the screen and return its cleanup (FT05). Call the cleanup when the job is
  `done` or `failed`: a finished job needs no stream.
- After an event, invalidate the keys. Never write the event into the cache.
- Many events in a row: TanStack Query cancels the running read and starts one new read. A screen with many
  viewers waits a random 0 to 1 second before the read, so they do not all ask at once.
- A read that answers 401 or 403 stops the stream and follows the session rules (`frontend-auth`).
- Progress shows in an element with `role="progressbar"`. Announce the start and the end, not each step.

## Deploy

- The public proxy speaks HTTP/2 to the browser. Without it, a browser opens 6 connections per site, and
  streams in a few tabs block every other request
  (<https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events>).
- The proxy does not buffer the stream, and its read timeout is longer than the 15-second comment.

## Tests

- [ ] Three failures switch to polling, and the screen still ends in the right state.
- [ ] A hidden tab has no open stream. A visible one reads once and opens it again.
- [ ] Leaving the page closes the stream of the browser and of the API.
