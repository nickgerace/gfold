# Release

This document contains all information related to release.

## Versioning Scheme

See the [CHANGELOG](../CHANGELOG.md) for more information.

## Preparation Checklist

Run the commands in order. Stop if a command fails. Please note: these steps have only been tested
with `zsh`.

- [ ] Enter the previous release tag and the new CalVer tag

```zsh
read -r -p 'previous release tag: ' LAST_TAG &&
read -r -p 'new release tag: ' NEW_TAG &&
(
  set -e
  CALVER='^[0-9]{4}\.([1-9]|1[0-2])\.(0|[1-9][0-9]*)$'
  if [[ ! $LAST_TAG =~ $CALVER || ! $NEW_TAG =~ $CALVER ]]; then
    printf 'both tags must be CalVer\n' >&2
    exit 1
  fi

  jj git fetch --remote origin
  PREVIOUS=$(jj log --no-graph -T commit_id -r "tags(exact:\"$LAST_TAG\") & ::main@origin")
  if [[ -z $PREVIOUS ]]; then
    printf 'previous tag is missing from main: %s\n' "$LAST_TAG" >&2
    exit 1
  fi

  EXISTING=$(jj log --no-graph -T commit_id -r "tags(exact:\"$NEW_TAG\") | remote_tags(exact:\"$NEW_TAG\")")
  if [[ -n $EXISTING ]]; then
    printf 'tag already exists: %s\n' "$NEW_TAG" >&2
    exit 1
  fi
)
```

- [ ] Start a release change on the latest `main`

```zsh
jj new main@origin
```

- [ ] Review the changes since the previous release tag

```zsh
jj log -r "$LAST_TAG..main@origin"
jj diff --from "$LAST_TAG" --to main@origin
```

- [ ] Add a new section the version in [`CHANGELOG.md`](../CHANGELOG.md) with the current date
- [ ] Using the diff above, populate the new section with all user-relevant changes
- [ ] Update the section title and [`gfold/Cargo.toml`](../gfold/Cargo.toml) to match the new tag

```zsh
VERSION_EDIT="s/^version = \".*\"$/version = \"$NEW_TAG\"/"
if sed --version >/dev/null 2>&1; then
  sed -i -e "$VERSION_EDIT" gfold/Cargo.toml
else
  sed -i '' -e "$VERSION_EDIT" gfold/Cargo.toml
fi
```

- [ ] Verify that everything looks/works as expected:

```zsh
just ci
```

- [ ] Run `--generate-man` and verify that everything looks/works as expected

```zsh
just mangen
```

- [ ] Commit the change

```zsh
jj commit -m "gfold: update to $NEW_TAG" -m "Prepare gfold for release version $NEW_TAG."
```

- [ ] Test and verify the publishing workflow

```zsh
cargo publish --dry-run
```

## Release Checklist

- [ ] Capture the release revision and update `main`

```zsh
REV=$(jj log -r @- --no-graph -T commit_id) &&
jj bookmark set main -r "$REV"
```

- [ ] Push `main`

```zsh
jj git push --remote origin -b main
```

- [ ] Read the tag from the release commit's `gfold/Cargo.toml`:

```zsh
jj git fetch --remote origin &&
NEW_TAG=$(
  set -o pipefail
  jj file show -r "$REV" gfold/Cargo.toml |
    awk -F '"' '/^version = "/ && !found { print $2; found = 1 }'
) &&
test -n "$NEW_TAG" &&
jj tag set "$NEW_TAG" -r "$REV & ::main@origin"
```

- [ ] Push the tag

```zsh
jj git push --remote origin --tag "$NEW_TAG"
```

- [ ] Publish the crate from the tagged commit

```zsh
jj new "$NEW_TAG" &&
cargo publish
```

- [ ] Verify that the [crate](https://crates.io/crates/gfold) on `crates.io` looks correct
- [ ] Verify that the [GitHub release](https://github.com/nickgerace/gfold/releases) on the repository's releases page looks correct
