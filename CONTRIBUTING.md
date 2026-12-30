# Contributing to Marzuki Cloud

A clear correction to a confusing installation step is a useful first contribution. For a feature or a change to file handling, open an issue first so others can discuss scope and risks. Send vulnerabilities through [private reporting](SECURITY.md).

## Make a change

1. Sign in to GitHub and select **Fork** on the [project page](https://github.com/ArigatoChan69/marzuki-cloud-android). This creates your own copy.
2. In your copy, click **Code → HTTPS**. Copy the address. Replace YOUR-NAME in these commands with your GitHub username.
   ```sh
   git clone https://github.com/YOUR-NAME/marzuki-cloud-android.git
   cd marzuki-cloud-android
   git switch -c fix/folder-description
   ```
3. For text edits, preview Markdown and run `python3 scripts/check-docs.py` after staging. For application changes, follow [Linux setup](docs/development/BUILD.md), then run `scripts/check.sh` and `scripts/build.sh debug`. Rust-only changes can start with `cargo test --locked`.
4. Use synthetic files. Add a regression test for bugs. For a UI change include Android version, font scale, navigation and accessibility observations. For Drive work, keep the offline protocol tests deterministic and clearly separate device observations.
5. Review with `git status` and `git diff`. Stage only the files you intended to change. Run `git diff --cached`. Remove tokens, paths, account names, real links and personal images.
6. Run `git commit -m "Clarify the first folder scan"`, then `git push -u origin fix/folder-description`. Open **Compare & pull request** on GitHub. Choose this project's main branch as the destination. Describe the issue, behavior and tests. Respond to review in the same branch.

## Review standards

Keep changes small. Format Rust with `cargo fmt`. Keep Android framework operations in the Android layer. Document any change to scope, storage, permission inheritance or retry behavior. Update lockfiles and [notices](THIRD_PARTY_LICENSES.md) for dependency changes. Check the [conduct rules](CODE_OF_CONDUCT.md). Submit only work you have permission to distribute under the project terms.
