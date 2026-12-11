# Tests for scripts/packs.nu: `nur test-scripts` (or `nu
# scripts/packs.test.nu`). Stops at the first failing assertion.
use std/assert
use ./packs.nu *

# A throwaway git repository with crates/<dir>/package.json for `dirs`,
# committed once; returns its path.
def scratch-repo [dirs: list<string>]: nothing -> string {
    let repo = mktemp -d
    cd $repo
    ^git init -q
    ^git config user.name test
    ^git config user.email test@example.com
    for dir in $dirs {
        mkdir $"crates/($dir)"
        {dependencies: {pkg: "1.0.0"}} | save $"crates/($dir)/package.json"
    }
    ^git add -A
    ^git commit -q -m init
    $repo
}

def "test all-packs" [] {
    let table = all-packs
    assert equal ($table | length) 4
    assert equal ($table | where dir == octicons | first) {
        dir: octicons, crate: octicons-pack, npm: "@primer/octicons", task: oct
    }
    assert equal ($table | where dir == mdi | first | get npm) "@mdi/svg"
    assert equal ($table | where dir == fontawesome | first | get task) fa
}

def "test changed-packs" [] {
    let repo = scratch-repo [mdi octicons simple-icons]
    cd $repo
    for dir in [mdi octicons] {
        {dependencies: {pkg: "2.0.0"}} | save -f $"crates/($dir)/package.json"
    }
    ^git commit -q -am bump
    assert equal (changed-packs HEAD~1) [mdi octicons]
    assert equal (changed-packs HEAD) []
    cd /
    rm -rf $repo
}

# A pack bumped on the base branch after the PR branched off is not the
# PR's change.
def "test changed-packs-base-only" [] {
    let repo = scratch-repo [mdi octicons]
    cd $repo
    ^git branch -q base
    ^git checkout -q -b pr
    {dependencies: {pkg: "2.0.0"}} | save -f crates/mdi/package.json
    ^git commit -q -am "bump mdi"
    ^git checkout -q base
    {dependencies: {pkg: "3.0.0"}} | save -f crates/octicons/package.json
    ^git commit -q -am "bump octicons"
    ^git checkout -q pr
    assert equal (changed-packs base) [mdi]
    cd /
    rm -rf $repo
}

# The packs' current versions (crates/*/Cargo.toml).
def current-versions []: nothing -> record {
    all-packs | each {|p| {($p.crate): (open $"crates/($p.dir)/Cargo.toml" | get package.version)} } | into record
}

# The first push to main after the migration: every version is on
# crates.io, none has a `<crate>/v<version>` tag: nothing to release.
def "test unreleased-packs-all-published" [] {
    let versions = current-versions
    let found = unreleased-packs --published {|crate| [($versions | get $crate)] } --tags { [] }
    assert equal $found []
}

def "test unreleased-packs-new-version" [] {
    let versions = current-versions
    let published = {|crate| if $crate == octicons-pack { ["0.0.1"] } else { [($versions | get $crate)] } }
    let found = unreleased-packs --published $published --tags { [] }
    assert equal $found [{crate: octicons-pack, version: ($versions | get octicons-pack)}]
}

# Tagged but not on crates.io (its publish failed): re-run tag.yml rather
# than tag again.
def "test unreleased-packs-tagged" [] {
    let versions = current-versions
    let published = {|crate| if $crate == octicons-pack { [] } else { [($versions | get $crate)] } }
    let tag = $"octicons-pack/v($versions | get octicons-pack)"
    let found = unreleased-packs --published $published --tags { [$tag] }
    assert equal $found []
}

# Every pack's sources are regenerated for its npm package's version: a
# pack PR merged before regen.yml pushed would leave them stale (and the
# pack unreleased), so CI fails until they are.
def "test stale-packs" [] {
    assert equal (stale-packs) [] "regenerate them: nur gen --changed origin/main"
}

# Runs every test (`nur test-scripts`, part of `nur ci`).
export def run-tests [] {
    test stale-packs
    test unreleased-packs-all-published
    test unreleased-packs-new-version
    test unreleased-packs-tagged
    test changed-packs-base-only
    test all-packs
    test changed-packs
    print "packs.nu: all tests passed"
}

def main [] { run-tests }
