# Contributing

Thank you for taking an interest in Trindle Welcome. It is appreciated.

## Reporting a bug

- **Something broken or wrong in the Welcome?** Report it on the [Buildmorphic community](https://trindle.buildmorphic.com) first; GitHub issues are also welcome. Say which page, what you did, what you expected and what you saw. The version of Trindle helps. A picture of the window is welcome.
- **A step that is missing or unclear?** Say what you were trying to do and where the Welcome let you down. You do not need to write the fix.

## Changes to the code

Pull requests are welcome on GitHub. Open an issue first, or say in the pull request what it fixes or adds, so nobody builds something that cannot be taken.

- Keep one change to a pull request, small enough to read in one sitting.
- Run `cargo test --release` before you send it.
- Sign the contributor agreement before your change can be taken. See "Contributor agreement" below.
- The maintainers read your change, and when it is taken, put it into the Welcome's own working copy and publish it from there, so the history here stays one line. Your change is credited to you in that commit with a Co-authored-by line.
- A change is taken when it matches how Trindle is built, described in [how Trindle is built](https://github.com/trindle-os/trindle/blob/main/docs/how-trindle-is-built.md). One that goes another way is declined with a reason, and forking for that is welcome.

## Contributor agreement

Every contributor signs the [contributor copyright assignment](CLA-v1.md) once. It is an assignment: you give the copyright in what you contribute to the Maintainer named in that file. That keeps the whole of Trindle under one owner, who may change its licence, including to a proprietary or commercial-only one, without asking contributors. You may still use your own contribution as you like. It covers code, tests, documentation, translations, images and sounds sent as a pull request, a patch, or a file returned through a review sheet. Plain bug reports, issues, questions and ideas are not covered and need no agreement.

To sign:

1. Open your pull request.
2. A check posts a comment asking you to sign. Reply with the exact sentence it gives.
3. The check records your GitHub username, your GitHub account number, the date and time, and the pull request number. You do not sign again for later pull requests. A check in another Trindle repository may ask once more; that repeats the agreement and changes nothing.

If you contribute for a company or a university, or your employer may own what you write, read Part B of [CLA-v1.md](CLA-v1.md) first. Your employer signs it, or gives you written permission.

If you are under 18, do not sign. Report bugs and ideas instead.

Your GitHub username, account number and the date are kept on a public branch. When a change is taken, your name and email are made public in the Co-authored-by line.

## Security problems

Report these privately. See [SECURITY.md](SECURITY.md).

## Building and testing

The steps are in the "Building it" section of [README.md](README.md). Run `cargo test --release` before you send anything.

## Forking

Trindle Welcome is under the GNU General Public License, so you are always free to fork it and take it in your own direction.

## Contact

[distro@trindle.org](mailto:distro@trindle.org)
