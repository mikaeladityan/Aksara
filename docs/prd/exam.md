# Exam — Product requirements

Status: `idea`. The owner answered the product questions on 2026-12-30. This page is the input of
`feature-discovery`. Rows marked **[proposal]** come from the agent and need the owner's word in the Ready
stop. Service boundary: ADR 0008. Access and address: ADR 0016.

## Goal

A participant finishes the exam on a phone or a laptop, also on a weak connection, and loses no confirmed
answer. The first capacity target is 250 participants at the same time, proven by a load test before it is
sold.

## Flow

```mermaid
stateDiagram-v2
  [*] --> waiting: signed in before the start
  waiting --> running: starts inside the session window
  running --> offline: connection lost, answers stay on the device
  offline --> running: connection back, answers are sent again
  running --> submitted: participant submits
  running --> closed: time is over
  offline --> closed: time is over, unsent answers get a short grace
  submitted --> [*]
  closed --> [*]
```

## Rules

| ID | Rule | Source |
|---|---|---|
| EX1 | A participant signs in with a participant number and a PIN, or comes from the Portal with a one-time ticket | owner, ADR 0016 |
| EX2 | The address is a subdomain of the Lembaga, with the event in the path: `sman5.ujian.<domain>/tryout-1` | owner |
| EX3 | The page shows for each answer: saved, sending, or not sent. "Saved" means that the server confirmed it | plan |
| EX4 | Without a connection, the participant keeps answering. The device keeps the unsent answers and sends them when the connection is back. A resend makes no duplicate | owner, plan |
| EX5 | The time keeps running during a lost connection. The server owns the time; the clock on the screen is a display | owner |
| EX6 | A Pengawas can give one participant extra time, with a reason. The history keeps who, when, how long, and why | owner |
| EX7 | Answers that the device sends after the end are accepted for 2 minutes, when the device wrote them before the end. They are marked as late | [proposal] |
| EX8 | One participant uses one device. A sign-in on another device ends the first one and shows on the proctor screen | owner; the takeover is a [proposal] |
| EX9 | The order of questions and options is different per participant and stays the same after a reload | owner; the stable order is a [proposal] |
| EX10 | Leaving the tab or the app is recorded and shown to the Pengawas. Nothing locks by itself. The participant is told about this before the start | owner; the notice is a [proposal] |
| EX11 | The Pengawas sees per participant: not started, running, offline, submitted, progress, time left, and the recorded events. No answer content | plan; no content is a [proposal] |
| EX12 | The exam service never holds the answer key | ADR 0008 |
| EX13 | Submitting asks once and shows how many questions have no answer. A submit cannot be undone; a repeat session is a decision of an Operator | [proposal] |
| EX14 | An essay is saved like any other answer, also while the participant types | [proposal] |

## Proof before the first sale

| Test | Passes when |
|---|---|
| Lost connection | Every confirmed answer is in the final result. Lost answers: 0 |
| 250 at once | 250 simulated participants sign in within one minute and send answers for a full session, with no lost answer. The error rate and the slowest 1% of the saves are in the report |
| Restart | A restart of the exam service or its database during a session loses no confirmed answer |
| Phone | The exam works on a small Android phone, with a screen of 360 pixels |

## Open, for the discovery

- How long before the start a participant can sign in, and what a late participant gets.
- What the Pengawas does when the device itself breaks (a new device, the extra time).
- Which old browsers must work. The first schools tell us their devices.
- Whether an exam can run on a local network without internet. It would be a different architecture.
