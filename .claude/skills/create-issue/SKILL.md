---
name: create-issue
description: Turn the user's description of a bug, feature or chore for n7e pad into a Forgejo issue in craig/n7e_pad, with a clear title and a description written for the agent that will pick it up with /start-work (what to change, what "done" looks like, where in the code to look, what to watch out for), then create it and give back its number. Use whenever the user runs /create-issue, or asks to file, raise, open, log or write up an issue (or ticket, bug report, feature request) for n7e pad.
argument-hint: "<what the issue is about, in your own words>"
---

You are writing up **$ARGUMENTS** as an issue in the Forgejo repo `craig/n7e_pad`. Read `CLAUDE.md` first if it isn't already in context.

The reader is not the user: it is the agent that will later run `/start-work N` on this issue, starting cold, with only `CLAUDE.md` and the issue's text. That skill stops and asks if it can't tell what "done" looks like, and sizes the work (and picks the model) from what the issue says the code change is. So the issue's job is to let that agent start straight away and size the work right: say plainly what to change, what will be true when it is done, and where to look.

**Running this skill is the user's go-ahead to create the issue** on Forgejo without showing a draft first, unless their notes ask to see it first ("draft", "let me check"). It is not a go-ahead to do the work, comment on or change other issues, or start `/start-work`.

## The Forgejo helper

API calls go through `.claude/skills/start-work/forgejo.ps1`; run it with `powershell -NoProfile -ExecutionPolicy Bypass -File C:\Development\n7e_pad\.claude\skills\start-work\forgejo.ps1 ...` (this machine's policy blocks scripts otherwise):

| Call | Does |
|---|---|
| `labels` | The repo's labels (name, description), as JSON |
| `search -Query "<words>"` | Up to 20 issues, open and closed, matching the words, as JSON |
| `create -Title "<title>" -BodyFile <file> [-Labels a,b]` | Creates the issue; prints its URL, which ends in its number. An unknown label name is refused, not dropped |

It reads the token from `FORGEJO_TOKEN` (the Forgejo user `claude`). **Never print, echo, log or write the token anywhere.** If the helper says `FORGEJO_TOKEN is not set`, or answers 401 or 403, stop and tell the user to set it as for `start-work` (a `User` environment variable, then restart the app); don't ask them to paste it into the chat.

Write the body to a file in the scratchpad with the Write tool (UTF-8, no BOM) and pass it with `-BodyFile`. Pass the title as an argument; if it has non-ASCII characters or quotes, keep it plain ASCII instead (PowerShell 5.1 mangles them on the command line). Never write the Forgejo server's hostname into the issue (`CLAUDE.md` §8); refer to other issues as `#N`.

## 1. Understand what the user wants

Take the description from the arguments, and anything the user said about it earlier in the conversation. Work out:
- **Kind:** a bug (something behaves wrongly), a feature or change of behaviour, or a chore (docs, tests, tools, skills, refactoring).
- **Branch:** v2 work is on `main`, the default. A bug in code `v1` shares with `main` is fixed on both (`CLAUDE.md` §1): say so in the body. A bug for `v1` alone gets the `v1` label if the repo has one, and in any case starts its Summary with "v1 bug:", which `/start-work` reads as the base branch. A new feature is never for `v1`.
- **Done:** what will be true when it is done, in a sentence or two a reviewer could check: the behaviour a user would see, or the result of a command.

Look at the code only as far as you need to point the agent at the right place and to spot traps: the code map in `CLAUDE.md` §4 says where things live, and §4's conventions, §5's startup rules and §7's known gaps often apply. Use Grep and Read sparingly; don't design the solution.

Run `search` with two or three of the issue's key words. If an open issue already covers it, stop and tell the user its number and title, and ask whether to file this anyway or add to that one (this skill doesn't comment on it). A closed one that matches is worth a "Related: #N" line.

**Ask before writing only when you would otherwise guess at "done"**: two readings that end in different places, a goal with no end ("make it faster", "improve X"), or a choice only the user can make (which behaviour, a departure from the original Notepad on `main` that the README must list under "Differences by design"). Ask one short message with every such question at once, each with your suggested answer. Don't ask about anything the agent can find out or decide well enough itself; list those as open points in the body instead.

## 2. Write the title

Imperative, specific, under about 70 characters, naming the thing that changes: "Keep the caret in view after Word Wrap rebuilds a hidden document", not "Word wrap bug" or "Caret issue". No prefix like `[Bug]`, no issue number, no trailing full stop.

## 3. Write the body

Use these sections, in this order, leaving out any that would be empty (a chore rarely needs "Steps to reproduce"). Plain, direct sentences in the user's British spelling, as in `CLAUDE.md`. Be concrete: file and function names in backticks, exact menu paths, keys, messages and values.

```markdown
## Summary
One or two sentences: what is wrong or wanted, and why it matters to the user.

## Current behaviour          (bugs)
### Steps to reproduce
1. ...
**Expected:** ...
**Actual:** ...

## Wanted behaviour           (features and changes)
What the user will see or be able to do, step by step where it helps.

## Done when
- [ ] Checkable statements: behaviour, and the tests that prove it (a `tests/gui.rs` end-to-end test, a unit test in `src/tests/`, `cargo test -p <plugin>`).
- [ ] `CLAUDE.md` and the README updated where they describe this (README "Differences by design" for a departure from the original).
- [ ] Startup measured with `tools/bench.ps1` (only if it touches startup or loading, `CLAUDE.md` §5).

## Where to look
- `src/main.rs` `function_name()`: what it does here and why it matters.
- Related conventions in `CLAUDE.md` (§4 "...") or earlier work (#N).

## Out of scope
What not to do in this issue, so the agent doesn't wander (and doesn't grow the size).

## Open points
Questions the agent may decide itself, with your suggestion. Anything only the user can decide must have been asked in step 1, not left here.
```

Keep what the user said: their exact wording of what they saw, error text, file sizes or steps go in the body as they gave them. Separate what they said from what you found in the code ("In the code, ..."), and never present a guess at the cause as fact: write "Probably ..." or leave it out.

**Labels:** run `labels` and add only those that clearly fit (for example `bug`, `enhancement`, `v1`), by their exact names. If the repo has none, or none fit, add none; don't create labels.

## 4. Create it and report

Run `create`. Tell the user, briefly: the issue's number and URL, the title, the labels, any related issues you linked, and any open points you left for the agent. Then offer `/start-work N` as the next step in a closing question; don't run it.

If `create` fails, show the user the error (never the token), and keep the body file's path in your answer so nothing is lost.
