import { afterNavigate, beforeNavigate, goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { leaveStep } from "./leave.ts";

/**
 * Asks before a link or Back drops a draft (DS-O05). Call it while the component starts, and show a
 * DiscardDialog while `asking` is true.
 */
export function guardDraft(dirty: () => boolean) {
  let target = $state.raw<{ to: URL; route: string | null; delta?: number }>();
  let allowed = false; // not state: nothing renders it

  beforeNavigate((navigation) => {
    const { to, willUnload } = navigation;
    const back = navigation.type === "popstate";
    const step = leaveStep({ dirty: !allowed && dirty(), to, back, willUnload });
    if (step === "pass") return;
    navigation.cancel();
    if (step === "ask" && to) {
      const delta = navigation.type === "popstate" ? navigation.delta : undefined;
      target = { to: to.url, route: to.route.id, delta };
    }
  });
  afterNavigate(() => {
    allowed = false;
  });

  return {
    get asking() {
      return target !== undefined;
    },
    /** The next navigation is one that the component starts itself, after its own question. */
    allow() {
      allowed = true;
    },
    stay() {
      target = undefined;
    },
    leave() {
      const next = target;
      target = undefined;
      if (!next) return;
      allowed = true;
      // A page outside the signed-in area can send a live session back here. SvelteKit would keep this
      // component and its draft, so load in full.
      if (!next.route?.startsWith("/(app)")) location.assign(next.to.href);
      else if (next.delta !== undefined) history.go(next.delta);
      // reason: a path of this app, taken from the navigation that was stopped
      else void goto(resolve(`${next.to.pathname.slice(1)}${next.to.search}` as ""));
    },
  };
}
