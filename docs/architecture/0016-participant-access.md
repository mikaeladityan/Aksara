# 0016 Participant access and exam address

Status: Accepted 2026-12-30 (owner). The details marked as proposal wait for the exam design.

## Context

Pupils often have no email. Open events need self-registration. The exam runs on another service that must
not call the Portal while an exam runs (ADR 0008). The address should look like it belongs to the customer.

## Decision

- **Two paths.** A participant with a Portal account starts from the Portal. A participant from an imported
  list signs in with a participant number and a PIN, without an account.
- **From the Portal:** the Portal issues a one-time ticket that lives for a minute. The exam service swaps it
  for its own session.
- **Number and PIN:** they travel with the exam package, the PIN as a hash. The exam service checks them alone.
  They work only for their event and around its session time.
- **Address:** one subdomain per Lembaga, the event in the path. The subdomain picks the logo and nothing
  else: it never gives access to data.
- **Cookies** use the `__Host-` prefix, so a session of one Lembaga is invisible to another subdomain.

Proposal: a PIN of 6 random characters without look-alikes, 5 wrong PINs lock a participant for 5 minutes, and
a Pengawas can unlock at once. A limit per address must allow a school where everybody shares one IP.

## Consequences

- The exam app needs a wildcard domain and certificate, and a list of reserved names.
- A lost card is a task of the Operator: print again, or make a new PIN. A new PIN must reach a published
  package.

## Revisit when

- A customer wants its own domain.
