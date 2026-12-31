import { ApiError, unwrap } from "@aksara/web-core/api-error";
import { safeRedirect } from "@aksara/web-core/safe-redirect";
import { redirect } from "@sveltejs/kit";
import { withRedirect } from "#lib/features/auth/redirect.ts";
import type { NoticeReason } from "#lib/features/auth/schema.ts";
import {
  clearGoogleLink,
  takeGoogleFlow,
  writeGoogleLink,
  writeSession,
} from "#lib/server/session.ts";
import { signInTarget } from "#lib/server/sign-in-target.ts";
import type { RequestHandler } from "./$types";

/** ui.md → the table of answers. Any other failure is `google_failed`. */
const REASONS: Record<string, NoticeReason> = {
  google_email_unverified: "google_unverified",
  google_other_identity: "google_other",
  google_flow_invalid: "link_expired",
};

const back = (reason: NoticeReason, target = "/") => withRedirect("/login", target, reason);

/** The return address of Google. No page: it only redirects. */
export const GET: RequestHandler = async (event) => {
  // First of all: a flow works once.
  const flow = takeGoogleFlow(event.cookies);
  // The cookie is input of the browser, so the return page is checked again (AB11).
  const target = safeRedirect(flow?.redirect ?? null, "/");
  if (event.url.searchParams.has("error")) redirect(303, back("google_cancelled", target));
  const code = event.url.searchParams.get("code");
  const state = event.url.searchParams.get("state");
  // No cookie: the flow ended, or it was used and the page came back with Back.
  if (!flow) redirect(303, back("link_expired", target));
  if (!code || !state) redirect(303, back("google_failed", target));

  let answer;
  try {
    answer = unwrap(
      await event.locals.api.POST("/portal/auth/google/finish", {
        body: { code, state, flow_token: flow.flow_token },
      }),
    );
  } catch (cause) {
    // Google does not own the address: the person confirms it by mail first (BR28).
    if (cause instanceof ApiError && cause.code === "google_confirm_email") {
      redirect(303, withRedirect("/register", target, "google_confirm"));
    }
    const reason =
      cause instanceof ApiError && Object.hasOwn(REASONS, cause.code)
        ? REASONS[cause.code]
        : undefined;
    redirect(303, back(reason ?? "google_failed", target));
  }

  if (answer.status === "link_required") {
    writeGoogleLink(event.cookies, {
      challenge_token: answer.challenge_token,
      email: answer.email,
    });
    redirect(303, withRedirect("/login/link", target));
  }
  writeSession(event.cookies, answer.token, new Date(answer.expires_at));
  clearGoogleLink(event.cookies);
  redirect(303, await signInTarget(event, answer.token, target));
};
