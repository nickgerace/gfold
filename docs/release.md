# Release

This document contains all information related to release.

## Versioning Scheme

See the [CHANGELOG](../CHANGELOG.md) for more information.

## Preparation Checklist

Run the commands in order in the same `bash` or `zsh` session. Stop if a command fails.

- [ ] Enter the previous release tag and the new CalVer tag

```sh
printf 'previous release tag: ' &&
IFS= read -r LAST_TAG &&
printf 'new release tag: ' &&
IFS= read -r NEW_TAG &&
(
  CALVER='^[0-9]{4}\.([1-9]|1[0-2])\.(0|[1-9][0-9]*)$'
  if [[ ! $LAST_TAG =~ $CALVER || ! $NEW_TAG =~ $CALVER ]]; then
    printf 'both tags must be CalVer\n' >&2
    exit 1
  fi

  jj git fetch --remote origin || exit 1
  PREVIOUS=$(jj log --no-graph -T commit_id -r "tags(exact:\"$LAST_TAG\") & ::main@origin") || exit 1
  if [[ -z $PREVIOUS ]]; then
    printf 'previous tag is missing from main: %s\n' "$LAST_TAG" >&2
    exit 1
  fi

  NEW_TAG_QUERY="exact:\"$NEW_TAG\""
  EXISTING=$(jj log --no-graph -T commit_id -r "tags($NEW_TAG_QUERY) | remote_tags($NEW_TAG_QUERY)") || exit 1
  if [[ -n $EXISTING ]]; then
    printf 'tag already exists: %s\n' "$NEW_TAG" >&2
    exit 1
  fi
)
```

- [ ] Start a release change on the latest `main`

```sh
jj new main@origin
```

- [ ] Review the changes since the previous release tag

```sh
jj log -r "$LAST_TAG..main@origin"
```

- [ ] Review the overall diff

```sh
jj diff --from "$LAST_TAG" --to main@origin
```

- [ ] Add a new section for the version in [`CHANGELOG.md`](../CHANGELOG.md) with the current date
- [ ] Using the diff above, populate the new section with all user-relevant changes
- [ ] Update the section title and [`gfold/Cargo.toml`](../gfold/Cargo.toml) to match the new tag

```sh
VERSION_EDIT="s/^version = \".*\"$/version = \"$NEW_TAG\"/"
if sed --version >/dev/null 2>&1; then
  sed -i -e "$VERSION_EDIT" gfold/Cargo.toml
else
  sed -i '' -e "$VERSION_EDIT" gfold/Cargo.toml
fi
```

- [ ] Verify that everything looks/works as expected

```sh
just ci
```

- [ ] Run `--generate-man` and verify that everything looks/works as expected

```sh
just mangen
```

- [ ] Commit the change

```sh
jj commit -m "gfold: update to $NEW_TAG" -m "Prepare gfold for release version $NEW_TAG."
```

- [ ] Test and verify the publishing workflow

```sh
cargo publish --dry-run
```

## Release Checklist

- [ ] Capture the release revision and update `main`

```sh
REV=$(jj log -r @- --no-graph -T commit_id) &&
jj bookmark set main -r "$REV"
```

- [ ] Push `main`

```sh
jj git push --remote origin -b main
```

- [ ] Read the tag from the release commit's `gfold/Cargo.toml`

```sh
jj git fetch --remote origin &&
NEW_TAG=$(
  set -o pipefail
  jj file show -r "$REV" gfold/Cargo.toml | awk -F '"' '/^version = "/ && !found { print $2; found = 1 }'
) &&
test -n "$NEW_TAG" &&
jj tag set "$NEW_TAG" -r "$REV & ::main@origin"
```

- [ ] Push the tag

```sh
jj git push --remote origin --tag "$NEW_TAG"
```

- [ ] Publish the crate from the tagged commit

```sh
jj new "$NEW_TAG" &&
cargo publish
```

- [ ] Verify that the [crate](https://crates.io/crates/gfold) on `crates.io` looks correct
- [ ] Verify that the [GitHub release](https://github.com/nickgerace/gfold/releases) on the repository's releases page looks correct
