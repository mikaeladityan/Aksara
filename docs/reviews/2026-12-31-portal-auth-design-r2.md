# Review — portal-auth DESIGN r2

Reviewed commit: 961491e5f26ef56b705bb9e3eab9369992023cc5 (delta from 7d8c3e4)
Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, contained in an Orca worktree
Verdict: REVISE

- F1, medium, S11, `docs/modules/portal-auth/README.md:172`: a stable `Message-ID` does not stop a second mail when the worker crashes
  after the SMTP answer.
  **Accepted, with another fix than suggested.** A key of the provider would tie the product to one provider, and the owner has not chosen
  one. The worker now claims the mail id in our own table `mail_deliveries` before the send, so each mail leaves at most once. AB17 tests
  it. The cost is a lost mail after a crash; the person can ask again.

The findings of r1 are closed.

Coverage: the whole delta, S11, T08, J03, the Consumer rule, race, idempotency, N+1, and the OWASP lists at design level.
Limitations: no implementation exists at this stage.
