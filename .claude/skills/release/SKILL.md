---
name: release
description: Publish a Forgejo release of n7e pad (craig/n7e_pad) for an existing tag, with release notes written as a changelog of what changed since the previous release. Use whenever the user runs /release <tag> (e.g. /release v2.0.0), or asks to make, publish or cut a release for a tag.
argument-hint: "<tag, e.g. v2.0.0>"
---

You are publishing a Forgejo release for the tag **$ARGUMENTS** in `craig/n7e_pad`. Read `CLAUDE.md` first if it isn't already in context (§1 for the `v1`/`main` branches, §8 for Forgejo).

**Running this skill is the user's go-ahead to create the release on Forgejo** without showing the notes first, unless their arguments ask to see a draft. It is not a go-ahead to create, move or push a tag, push a branch, or change any file in the repo.

Publishing starts `.forgejo/workflows/release.yml`, which builds the tag and attaches the exe, the zip with the plugins and `SHA256SUMS.txt`. Don't upload anything yourself.

## 1. Check the tag

- `git fetch origin --tags`, then `git rev-parse --verify "refs/tags/<tag>"`. If the tag doesn't exist on origin (`git ls-remote --tags origin <tag>` prints nothing), **stop**: tell the user to create and push it (tags are signed, `CLAUDE.md` §8). Don't make it yourself.
- The tag must look like `vX.Y.Z`. Otherwise stop and ask.

## 2. Find the previous release

`git describe --tags --abbrev=0 "<tag>^"` gives the nearest earlier tag reachable from this one, which is the right base on both lines: a `v1.x.y` tag on `v1` finds the last `v1` tag, and the first `v2` tag finds `v1.1.3`, where `v1` branched off (v1 fixes after the branch point aren't in `main`'s history, and rightly aren't listed). If there is none, the release covers everything up to the tag.

## 3. Gather what changed

- `git log --first-parent --format='%h%x09%s' <prev>..<tag>`: on `main` almost every entry is `Merge pull request '<title>' (#N) from <branch> into main`; the branch name `issue-K-...` gives the issue number K. Other entries are direct commits.
- For a merged PR whose title alone doesn't say what a user would notice, read its description (`forgejo.ps1 pull -Number N`, which prints `body`) or the issue's (`forgejo.ps1 issue -Number K`). Don't read every one; most titles are enough.
- Merges of `main` into a branch (`Merge remote-tracking branch ...`) are noise: skip them.
- For a major or minor release, also skim `README.md`'s "Differences by design" and the diff of `README.md` (`git diff <prev> <tag> -- README.md`) for behaviour a user should be told about.

## 4. Write the notes

Write `release-notes.md` in the scratchpad with the Write tool (UTF-8, no BOM). Write for someone deciding whether to upgrade, not for a developer:

```markdown
<One or two sentences: what this release is about.>

## New
- <What a user can now do, in plain words> (#PR)

## Changed
- <Behaviour that is different now, and how to get the old one back if there is a way> (#PR)

## Fixed
- <What was wrong and is now right> (#PR)

## Plugins
- <New or changed plugins, and that deleting plugins\<name>.dll turns one off>

## Under the hood
- <CI, tests, tools, docs, skills: one line each, or grouped>

**Full changelog:** <prev>...<tag>
```

- Leave out empty sections. One line per change; group several PRs for one feature into one line with all their numbers.
- Refer to PRs and issues as `#N`; never write the Forgejo server's hostname (`CLAUDE.md` §8). No Claude or AI attribution.
- Upgrade notes go at the top, under the summary, when there are any: settings moved (v2 keeps them in `~\.n7e_pad\config`, not the registry), files to delete (an old `plugins\files.dll`), features removed (printing on `main`).

## 5. Publish

Run, from the repo root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .claude\skills\start-work\forgejo.ps1 release -Tag <tag> -Title "n7e pad <tag>" -BodyFile <scratchpad>\release-notes.md
```

It prints the release's URL. HTTP 409 means the tag already has a release: tell the user, and don't delete or edit it unless they ask. 401 or 403: the token (`FORGEJO_TOKEN`, Forgejo user `claude`) is missing or lacks repository write; tell the user, never print the token.

Report the URL and the notes' section headings in a line or two, and say the release workflow is now building the assets.
