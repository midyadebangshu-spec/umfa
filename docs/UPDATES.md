# Updates for Umfa's own apps

A plan, written 27 December 2026. Step 1 is written; no ISO has been built with
it, and there is no source to update from yet.

## The gap

Our apps and widgets were copied into the image, not packaged, so an installed
computer never got a fix for them. Step 1 makes them a package.

A related fault: the image wrote Umfa's name over `/usr/lib/os-release`, a file
of the `base-files` package, so its next update put the base system's back. The
package now diverts that file.

## How it will work

Umfa gets its own signed apt repository. Its updates then arrive with Debian's:

- in "System Updates" (Discover), as now;
- by themselves, if automatic updates are on;
- with a restore point before each, on a Btrfs install (Snapper's apt hook).

No updater of our own to write.

## Two packages

| Package | Holds |
|---|---|
| `umfa-keyring` | Our public keys, the source's address, the automatic update rule |
| `umfa-desktop` | Programs, widgets, themes, icons, menu entries, services, defaults |

One package for the desktop, so a widget never meets an older program than the
one it was written for. It is small: the art is a few MB and the programs under
about 50 MB before compression.

`Depends` lists only what Umfa cannot run without, such as `kdialog`, so a new
need arrives with the update. Apps a person may uninstall (Firefox, the
calculator) go under `Recommends`, or uninstalling one would be refused.

## Files that belong to others

A package may not carry another package's file, so a setup script
(`packaging/setup/apply.sh`) changes them after each install or update:

| What | How |
|---|---|
| `os-release`, lock screen, logo, boot splash picture | `dpkg-divert`: ours takes the place, the owner's updates are kept beside it |
| KDE defaults and default apps in `/etc/xdg` | Written again after each update of ours; a person's own settings come first |
| Language script that would bring LibreOffice back | Edited again when its package brings it back |
| Installer names and live session | Image only (`scripts/rebrand.sh`): not used after installing |

## Where it is hosted

GitHub Pages, from a new public repository that holds only built packages. The
source repository stays private.

GitHub's limits, read 27 December 2026
([limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)):
1 GB site, and a soft limit of 100 GB a month. Pages may not be used to run an
online business; the pages read say nothing either way about software
downloads. At 20 MB an update (a guess), 100 GB is about 5,000 computer updates
a month.

If that is outgrown: Cloudflare R2 includes 10 GB of storage and 10 million reads
a month, and does not charge for downloads
([pricing](https://developers.cloudflare.com/r2/pricing/)).

The address is written into every installed computer. With our own domain the
host can change later without the computers noticing.

Chosen on 29 December 2026: GitHub's address for now, a domain later. GitHub
redirects the old address to the domain while the public repository and the
account stay, and an update then carries the new address. Not tried. The build
publishes signed, empty lists once, so that there is something to read.

With automatic updates on, three things install by themselves: Debian's security
fixes, Umfa's own packages, and Firefox from Mozilla. None is tried on an
installed computer yet.

## Signing

- The developer makes the key. The private half is a secret of the private
  repository's workflow, with a copy kept offline.
- A spare key is made at the same time and kept offline only. Its public half
  ships in `umfa-keyring` from the start, so a lost or leaked key can be replaced.

## Releasing

A workflow started by hand builds, tests, packages and signs.

1. It publishes to `testing`.
2. Install it on a test computer.
3. Promote the same files to `stable`.

Versions are `0.1.<number of commits>` and only go up. A bad release is undone by
publishing the older code under a higher number.

## Privacy

Looking for updates is plain apt fetching files: no identifier, no counting. The
host sees the IP address, and GitHub logs it, for a time we cannot set.
`PRIVACY.md` says so.

## Licences

Decided 29 December 2026: Umfa is under the GPL, version 3 or later
(`LICENSE`, `COPYRIGHT`), and the development repository stays private. Welcome
is version 3 only, as it started from Lubuntu's and Kubuntu's code.

**Written, not yet run in CI:** `scripts/source-archive.sh` archives what builds
Umfa, with the Rust libraries. The build attaches it to the release, and
publishing puts it in the public repository's `source/` folder, refusing a
desktop package without it. So each published version's source is public. Offer
it beside the ISO wherever that is downloaded. It covers Umfa only: the
download page must also say where the source of Debian's programs in the ISO is
(the release notes name snapshot.debian.org).

## Steps

1. **Written.** `scripts/build-package.sh` builds `umfa-desktop`, and the image
   installs it. `umfa-keyring` is built only when given keys and an address, so
   not until step 3. Tried here with stand-in programs and stand-in Ubuntu
   packages: install, Ubuntu's update, Umfa's update and removal.
2. **Written, not yet run** (`scripts/test-package.sh`). In CI, inside a Debian 13 container: install, then upgrade from the
   previous build.
3. **Written; needs your setup, below.** `scripts/make-keys.sh`,
   `scripts/publish-repo.sh` and the "Publish update" workflow. Tried here with
   throwaway keys and the real `apt`: it takes a signed update, and refuses a
   changed file or a stranger's key.
4. **Check written; needs an installed computer.** Install the ISO on a real
   computer or a VM with its own disk, then:

   ```bash
   bash /usr/share/umfa/setup/check.sh before
   ```

   Change something first (wallpaper, a pinned app), so there is something to
   keep. Publish a newer build to `testing`, set the computer's
   `/etc/apt/sources.list.d/umfa.sources` suite to `testing`, update, restart, and:

   ```bash
   bash /usr/share/umfa/setup/check.sh after
   ```

   Look at "Starting the computer". Boot loader updates take their folder name
   from the system's name (`EFI/umfa`), while Debian's signed loader reads its
   menu from `EFI/debian`. Whether that can stop an installed Umfa from starting
   is **not known**: find out before anyone else installs it.
   Then decide about automatic installation.
5. **Done** (draft): `PRIVACY.md`.

Only computers installed from an ISO that has `umfa-keyring` get updates, so do
this before the first release.

## Setting it up (once)

The keys, the repository and the secrets are yours to make.

1. Create a **public** repository for the packages, such as `umfa-packages`, with
   a README. In its Settings, Pages: publish from the `main` branch.
2. Make the keys, then commit the public file it writes:

   ```bash
   ./scripts/make-keys.sh ~/umfa-keys
   ```

3. Public repository, Settings, Deploy keys: add `deploy-key.pub`, with write
   access.
4. This repository, Settings, Secrets and variables, Actions:
   - secret `UMFA_SIGNING_KEY`: the contents of `signing-key.asc`
   - secret `UMFA_PACKAGES_KEY`: the contents of `deploy-key`
   - variable `UMFA_PACKAGES_REPO`: `<account>/umfa-packages`
5. Set `UMFA_REPO_URL` in `config.sh`: `https://<account>.github.io/umfa-packages`,
   or our own domain pointed at it.
6. Move `spare-key.asc` off the computer, keep a copy of `signing-key.asc` with
   it, and delete the folder.

GitHub offers a workflow's "Run" button only once its file is on `main`.

To send an update without an ISO, from any branch:

```bash
gh workflow run build-iso.yml --ref BRANCH -f iso=false -f send=testing
```

`send=everyone` puts it in `testing` and `stable` at once, which installed
computers read: use it only while no one else has Umfa.

To release: build the ISO (`build-N`), run "Publish update" with `testing` and
that name, try it on a computer set to `testing`, then run it with `promote`.

If the signing key is lost or seen: put the spare in `UMFA_SIGNING_KEY` and its
password in `UMFA_SIGNING_PASSWORD`. Installed computers already trust it.

## To decide

| Question | Suggestion |
|---|---|
| Install Umfa's updates by themselves when automatic updates are on? | Yes |
| Buy a domain before the first release? | Yes |
| Make the source public, or only that of the two GPL-linked apps? | Decide before release |
