# Stale data: second tab, second user

## Tab channel (FD10)

In `packages/web-core`. It knows no identity: the app passes its name and the actor id.

```ts
export type QueryKey = readonly unknown[];
type TabMessage = { account: string; keys: QueryKey[] };

export function createTabSync(app: string, account: string, onKeys: (keys: QueryKey[]) => void) {
    const channel = new BroadcastChannel(`aksara-${app}`);
    channel.onmessage = ({ data }: MessageEvent<TabMessage>) => {
        if (data.account === account) return onKeys(data.keys);
        channel.close(); // one reload is enough
        location.reload();
    };
    channel.postMessage({ account, keys: [] } satisfies TabMessage);
    return {
        changed: (...keys: QueryKey[]) => channel.postMessage({ account, keys } satisfies TabMessage),
        close: () => channel.close(),
    };
}
```

- The signed-in layout opens it and closes it on sign-out and on an account change.
- One helper does both steps after a mutation: invalidate in this tab, then `changed(...)` for the others. A
  feature never calls `postMessage`.
- The other tab runs `invalidateQueries` for each key. A key holds no name, email, or search text (FS11), so
  send the short prefix, for example `["accounts"]`.
- A message with another account means that the browser signed in as somebody else. The tab loads again: it would show one person
  and act as another. A draft of the old account is dropped. Each tab announces its account when it opens, and the sign-out sends an
  empty one.
- Portal: the active Lembaga is a part of `account`, as `<account id>:<tenant id>`.

## Page without a draft

Nothing to build. `staleTime` is 30 seconds, and TanStack Query reads again on focus. Do not switch off
`refetchOnWindowFocus`. Show the old rows, dimmed, until the new ones arrive.

## Open edit form (FD11)

1. The form copies the record and its `version` when it opens. Later reads never write into the form.
2. While the form is open, the detail query runs with `refetchInterval: 60_000`. TanStack Query pauses it in a
   hidden tab; leave `refetchIntervalInBackground` off.
3. `const changed = $derived(record.data !== undefined && record.data.version !== form.version)`.
4. `changed` shows the banner of DS-M09 above the form. The user can keep typing.
5. "Muat ulang" fills the form from the new record and takes its `version`. With a draft, it first asks
   "Buang perubahan?".
6. A save with the old `version` is still possible to press. The server answers 409, and the form shows the same
   text (`frontend-forms` → `stale_version`).
7. The record is gone (404): the banner says "Data ini sudah dihapus.", and the save button goes away.
8. After an own save, take the new `version` from the answer. Otherwise the own save raises the banner.

A create form has no record to watch. A choice in it can go inactive; the save says so (409 `inactive`).

## Backend

- Each edit DTO has a required `version`. The `UPDATE` holds `AND version = $n` and adds 1 (D12).
- The detail DTO returns `version`. Every write that changes a visible field of the record adds 1, also a
  status change and a background job.
