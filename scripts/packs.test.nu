# Tests for scripts/packs.nu: `nu scripts/packs.test.nu` (from the
# repository root). Exits non-zero on the first failing assertion.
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

def main [] {
    test all-packs
    test changed-packs
    print "packs.nu: all tests passed"
}
