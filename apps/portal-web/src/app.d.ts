import type { Api } from "#lib/server/api.ts";
import type { Actor, TenantList } from "#lib/server/actor.ts";

declare global {
  namespace App {
    /** "Berikutnya" marks its history entry, so "Sebelumnya" can go back to the page that the person saw. */
    interface PageState {
      back?: boolean;
    }
    /** The shape of every error that reaches the browser (FS06). `status` and `message` are built in. */
    interface Error {
      code?: string;
      requestId?: string;
    }
    interface Locals {
      requestId: string;
      api: Api;
      /** Loads the signed-in person at most once per request. */
      actor: () => Promise<Actor | null>;
      /** The own Lembaga and the active one, loaded at most once per request. */
      tenants: () => Promise<TenantList | null>;
    }
  }
}

export {};
