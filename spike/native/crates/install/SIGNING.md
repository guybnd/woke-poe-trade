# Signing the native app

Read on 24 December 2026. Nothing was bought and no account was made. Prices are
before tax and can change; check them again on the day.

## What a player sees

| | Unsigned (now) | Signed, new | Signed, known for a while |
|---|---|---|---|
| Downloaded setup | "Windows protected your PC", then More info, Run anyway | The same box until enough people ran it, with a verified name in it | No box |
| Smart App Control on (some Windows 11 PCs) [9] | Blocked, unless Microsoft already knows the file | Runs | Runs |
| Updates by the app itself | No box: they aren't downloaded by a browser | The same | The same |

- Microsoft gives no number for "known": several weeks and hundreds of clean installs [1].
- Without a signature each new setup file starts from nothing. With one, what the
  certificate has earned counts for the next release too [1].
- The dearer EV certificates no longer skip the box. Not worth their price [1][2].
- Our updates don't rest on this: every file is checked against the release's own list.

## What it costs

| Way | A year | Who can have it | Name shown | Catch |
|---|---|---|---|---|
| Microsoft Artifact Signing | about $120 ($9.99 a month) [2] | Organisations in the USA, Canada, EU, UK, Australia, New Zealand, Japan and others; private persons only in the USA and Canada [3] | The organisation's | Needs a paid Azure subscription; the check takes 1 to 30 working days [3]. Another Microsoft page lists fewer countries [2] |
| Certum Open Source, in their cloud | €49 [4] | A private person with an open source project; the page doesn't list countries | "Open Source Developer" and the person's own name | Signing goes through their phone and desktop apps, so a release needs a hand; how long it lasts isn't on the page |
| SSL.com, for a private person | $129, and $180 for signing in their cloud [5][6] | Government ID; the page doesn't list countries | The person's own name | 240 signatures a month in the cheapest plan |
| SSL.com, for an organisation | The same [6][7] | Business papers | The organisation's | The same |
| SignPath Foundation | Free [8] | Open source only, and they decide | SignPath Foundation, not ours | No part may be closed source: the game's pictures and Microsoft's loader in the program may rule it out. Each release approved by hand, and their text on the website |
| An EV certificate | $400 and up [2] | Organisations | The organisation's | No advantage left |

## Advice

1. Test builds stay unsigned.
2. Sign before the first release for all players, and keep the same certificate:
   what it has earned doesn't move to another one.
3. With a registered organisation in a listed country: Microsoft Artifact Signing.
   It works without a phone or a USB key in the way.
4. As a private person outside the USA and Canada: Certum if a hand at each
   release is fine, else SSL.com. Ask either first whether the country is served.
5. The own name of a private person is then visible to every player. That is the
   part to decide first.

## What has to be done here

Sign `woke-app.exe` and `woke-start.exe` before `woke-pack` makes the list (it has
their SHA-256), the uninstaller while NSIS writes it (`!uninstfinalize`), and the
setup last, each with a timestamp so it stays valid after the certificate ends.
That is about four signatures a release, in `packaging/build.sh`.

## Open

- Which countries Certum and SSL.com serve, and for how long Certum's lasts.
- Whether SignPath would take a game overlay: their terms don't name them.
- Microsoft's price page showed no number to a program; $9.99 is from its guides.
- How Smart App Control treats this app has not been tried on a PC.

## Sources

1. https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation (17 August 2026)
2. https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options (10 November 2026)
3. https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart (20 November 2026)
4. https://shop.certum.eu/open-source-code-signing-on-simplysign.html
5. https://www.ssl.com/products/software-integrity/code-signing/iv/
6. https://www.ssl.com/products/software-integrity/signing-service/ (from $15 a month)
7. https://www.ssl.com/products/software-integrity/code-signing/ov/
8. https://signpath.org/terms
9. https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview (6 October 2026)
